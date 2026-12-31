import { readFile } from 'node:fs/promises';
import { test, expect, fillLarge } from './fixtures';

const url = '/tools/htaccess-generate/';
const file = '.hta-file';
const notes = '.hta-notes';
const deep = (params: Record<string, string>) => `${url}?${new URLSearchParams(params)}`;
const ROOT = '# For Apache 2.4 (not 2.2). Save as .htaccess in the root folder of the website.\n';
const FOLDER = '# For Apache 2.4 (not 2.2). Save as .htaccess in the folder that it is for.\n';

// The worked example of the page. Apache 2.4.72 ran this file while the tool was built.
const EXAMPLE = `${ROOT}
# Error pages
ErrorDocument 404 "/404.html"

RewriteEngine On

# HTTPS and www
RewriteCond "%{HTTPS}" !=on [OR]
RewriteCond "%{HTTP_HOST}" "^example\\.com(?::[0-9]+)?$" [NC]
RewriteCond "%{HTTP_HOST}" "^(?:www\\.)?example\\.com(?::[0-9]+)?$" [NC]
RewriteRule "^" "https://www.example.com%{REQUEST_URI}" [R=301,L]
RewriteCond "%{HTTPS}" !=on
RewriteCond "%{HTTP_HOST}" "^([^:]+)"
RewriteRule "^" "https://%1%{REQUEST_URI}" [R=301,L]

# Redirects
RedirectMatch 301 "^/old-page\\.html/?$" "/new-page"
RedirectMatch 301 "^/blog(?:/+(.*))?$" "https://blog.example.com/$1"
`;

test('htaccess-generate: worked example, copy and download', async ({ page, context }) => {
  await context.grantPermissions(['clipboard-read', 'clipboard-write']);
  await page.goto(url);
  await page.check('#in-force_https');
  await page.selectOption('#in-host', 'www');
  await page.fill('#in-domain', 'example.com');
  await page.fill('#in-redirects', '/old-page.html /new-page\n/blog/* https://blog.example.com/*');
  await page.fill('#in-error_pages', '404 /404.html');
  await expect.poll(() => page.locator(file).textContent()).toBe(EXAMPLE);
  await expect(page.locator('.tool-content')).toContainText(EXAMPLE);
  await expect(page.locator(notes)).toContainText('Test with 302 first');

  await page.getByRole('button', { name: 'Copy file' }).click();
  await expect.poll(() => page.evaluate(() => navigator.clipboard.readText())).toBe(EXAMPLE);
  const [download] = await Promise.all([page.waitForEvent('download'), page.getByRole('link', { name: 'Download htaccess.txt' }).click()]);
  expect(download.suggestedFilename()).toBe('htaccess.txt');
  expect(await readFile(await download.path(), 'utf8')).toBe(EXAMPLE);

  await page.check('#in-behind_proxy');
  await expect(page.locator(file)).toContainText('RewriteCond "%{HTTP:X-Forwarded-Proto}" =http [NC,OR]');
  await page.selectOption('#in-redirect_code', '302');
  await expect(page.locator(file)).toContainText('[R=302,L]');
  await expect(page.locator(file)).not.toContainText('301');
});

test('htaccess-generate: deep link with access, caching and gzip', async ({ page }) => {
  await page.goto(deep({
    block_ips: '203.0.113.7', allow_ips: '203.0.113.0/24', auth_file: '/home/user/.htpasswd', auth_name: 'Staff only',
    cache_media: '1-month', cache_code: '1-year', compress: 'true', hide_listings: 'true',
  }));
  await expect.poll(() => page.locator(file).textContent()).toBe(`${FOLDER}
# No lists of files for folders without an index page
Options -Indexes

# Who can get in
AuthType Basic
AuthName "Staff only"
AuthBasicProvider file
AuthUserFile "/home/user/.htpasswd"
<RequireAll>
    Require valid-user
    Require ip 203.0.113.0/24
    Require not ip 203.0.113.7
</RequireAll>

# Browser caching
<IfModule mod_expires.c>
    ExpiresActive On
    ExpiresByType text/html "access plus 0 seconds"
    ExpiresByType image/* "access plus 1 month"
    ExpiresByType font/* "access plus 1 month"
    ExpiresByType audio/* "access plus 1 month"
    ExpiresByType video/* "access plus 1 month"
    ExpiresByType application/vnd.ms-fontobject "access plus 1 month"
    ExpiresByType application/font-woff "access plus 1 month"
    ExpiresByType text/css "access plus 1 year"
    ExpiresByType text/javascript "access plus 1 year"
    ExpiresByType application/javascript "access plus 1 year"
</IfModule>

# Compression
<IfModule mod_deflate.c>
    <IfModule mod_filter.c>
        AddOutputFilterByType DEFLATE text/html text/plain text/xml text/css text/javascript application/javascript application/json application/xml image/svg+xml
    </IfModule>
</IfModule>
`);
  await expect(page.locator(notes)).toContainText('Visitors need both');
});

test('htaccess-generate: unclear input is explained', async ({ page }) => {
  await page.goto(deep({ redirects: '/ https://new.example/' }));
  const out = page.locator('#tool-output');
  await expect(out).toContainText('/ can be the home page or the whole site', { timeout: 15000 });
  await expect(out).toHaveClass(/error/);
  await page.fill('#in-redirects', '/* https://new.example/*');
  await expect.poll(() => page.locator(file).textContent()).toBe(`${ROOT}\n# Redirects\nRedirect 301 "/" "https://new.example/"\n`);
  await expect(out).not.toHaveClass(/error/);
  await page.fill('#in-redirects', '/a /b\n/b /a');
  await expect(out).toContainText('never arrives');
  await page.fill('#in-redirects', '');
  await page.fill('#in-auth_file', '.htpasswd');
  await expect(out).toContainText('is not a full path');
  await page.fill('#in-auth_file', '');
  await page.fill('#in-block_ips', '<img src=x onerror=alert(1)>');
  await expect(out).toContainText('is not an IP address');
  await expect(out.locator('img')).toHaveCount(0);
});

test('htaccess-generate: examples and reset', async ({ page }) => {
  await page.goto(url);
  await expect(page.locator('#in-force_https')).not.toBeChecked();
  for (const [label, text] of [
    ['HTTPS and www', 'RewriteRule "^" "https://www.example.com%{REQUEST_URI}" [R=301,L]'],
    ['Move pages and a folder', 'RewriteRule "^shop\\.php/?$" "/products/lamp" [R=301,L,NE,QSD]'],
    ['Move to a new domain', 'Redirect 301 "/" "https://new.example/"'],
    ['React or Vue app', 'FallbackResource "/index.html"'],
    ['Faster static site', 'ExpiresByType text/css "access plus 1 week"'],
    ['Password for a folder', 'AuthName "Staff only"'],
    ['Block visitors', `<If "%{REQUEST_URI} == '/403.html'">`],
  ]) {
    await page.getByRole('button', { name: label }).click();
    await expect(page.locator(file)).toContainText(text);
  }
  await expect(page.locator(file)).not.toContainText('RewriteEngine');
  await page.locator('#tool-reset').click();
  await expect(page.locator('#in-block_ips')).toHaveValue('');
  await expect(page.locator('#in-host')).toHaveValue('keep');
  await expect.poll(() => page.locator(file).textContent()).toBe(FOLDER);
  await expect(page.locator(notes)).toContainText('No option is turned on');
});

test('htaccess-generate: the limit of 500 redirects', async ({ page }) => {
  await page.goto(url);
  const lines = Array.from({ length: 500 }, (_, i) => `/${i} /n${i}`);
  await fillLarge(page, '#in-redirects', lines.join('\n'));
  await expect.poll(() => page.locator(file).textContent()).toBe(`${ROOT}\n# Redirects\n${lines.map((_, i) => `RedirectMatch 301 "^/${i}/?$" "/n${i}"\n`).join('')}`);
  await fillLarge(page, '#in-redirects', [...lines, '/last /end'].join('\n'));
  await expect(page.locator('#tool-output')).toContainText('at most 500');
});
