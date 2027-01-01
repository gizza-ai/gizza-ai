import { test, expect, fillLarge } from './fixtures';

const url = '/tools/csp-generate/';
const notes = '.csp-notes';
const deep = (params: Record<string, string>) => `${url}?${new URLSearchParams(params)}`;

// The worked example of the page.
const EXAMPLE =
  "Content-Security-Policy: default-src 'self'; script-src 'self' https://cdn.example.com; style-src 'self' https://fonts.googleapis.com; font-src 'self' https://fonts.gstatic.com; object-src 'none'; base-uri 'self'; form-action 'self'; frame-ancestors 'self'";
// https://web.dev/articles/strict-csp
const STRICT = "script-src 'nonce-{RANDOM}' 'strict-dynamic'; object-src 'none'; base-uri 'none'";

test('csp-generate: worked example, all forms and copy', async ({ page, context }) => {
  await context.grantPermissions(['clipboard-read', 'clipboard-write']);
  await page.goto(url);
  await expect(page.locator('.tool-widget .tool-input').first()).toHaveId('in-preset');
  await page.selectOption('#in-preset', 'self-only');
  await page.fill('#in-script_src', 'https://cdn.example.com');
  await page.fill('#in-style_src', 'https://fonts.googleapis.com');
  await page.fill('#in-font_src', 'https://fonts.gstatic.com');
  await page.fill('#in-directives', "object-src 'none'");
  await expect.poll(() => page.locator('#csp-header').textContent()).toBe(EXAMPLE);
  await expect(page.locator('.tool-content')).toContainText(EXAMPLE);
  const value = EXAMPLE.slice('Content-Security-Policy: '.length);
  expect(await page.locator('#csp-report-only').textContent()).toBe(`Content-Security-Policy-Report-Only: ${value}`);
  expect(await page.locator('#csp-nginx').textContent()).toBe(`add_header Content-Security-Policy "${value}" always;`);
  expect(await page.locator('#csp-apache').textContent()).toBe(`Header always set Content-Security-Policy "${value}"`);
  expect(await page.locator('#csp-meta').textContent()).toBe(
    `<meta http-equiv="Content-Security-Policy" content="${value.replace("; frame-ancestors 'self'", '')}">`,
  );
  await expect(page.locator('#csp-reporting')).toHaveCount(0);
  await expect(page.locator(notes)).toContainText('The meta tag is without frame-ancestors');

  await page.getByRole('button', { name: 'Copy: nginx' }).click();
  await expect.poll(() => page.evaluate(() => navigator.clipboard.readText())).toBe(`add_header Content-Security-Policy "${value}" always;`);
});

test('csp-generate: deep link, strict with reports, report-only', async ({ page }) => {
  await page.goto(deep({ preset: 'strict', report_url: 'https://example.com/csp?x=%20', report_only: 'true' }));
  const value = `${STRICT}; report-uri https://example.com/csp?x=%20; report-to csp-endpoint`;
  await expect.poll(() => page.locator('#csp-header').textContent()).toBe(`Content-Security-Policy: ${value}`);
  expect(await page.locator('#csp-reporting').textContent()).toBe('Reporting-Endpoints: csp-endpoint="https://example.com/csp?x=%20"');
  expect(await page.locator('#csp-nginx').textContent()).toBe(
    `add_header Content-Security-Policy-Report-Only "${value}" always;\nadd_header Reporting-Endpoints 'csp-endpoint="https://example.com/csp?x=%20"' always;`,
  );
  expect(await page.locator('#csp-apache').textContent()).toContain('csp?x=%%20');
  await expect(page.locator('#csp-meta')).toHaveCount(0);
  await expect(page.locator(notes)).toContainText('new random value for every response');
  await page.uncheck('#in-report_only');
  await expect(page.locator('#csp-meta')).toContainText('http-equiv="Content-Security-Policy"');
});

test('csp-generate: every example gives a policy without an error', async ({ page }) => {
  await page.goto(url);
  const wanted: [string, string][] = [
    ['Strict with nonce', `${STRICT}; form-action 'self'; frame-ancestors 'self'`],
    ['Own site only', "default-src 'self'; object-src 'none'; base-uri 'self'; form-action 'self'; frame-ancestors 'self'"],
    [
      'Google Fonts and YouTube',
      "default-src 'self'; style-src 'self' https://fonts.googleapis.com; img-src 'self' data:; font-src 'self' https://fonts.gstatic.com; object-src 'none'; frame-src 'self' https://www.youtube.com https://www.youtube-nocookie.com; base-uri 'self'; form-action 'self'; frame-ancestors 'self'",
    ],
    [
      'App with API and WebSocket',
      "default-src 'self'; img-src 'self' data: blob:; connect-src 'self' https://api.example.com wss://live.example.com; object-src 'none'; base-uri 'self'; form-action 'self'; frame-ancestors 'none'",
    ],
    ['Nobody may embed the page', "frame-ancestors 'none'"],
    ['Test with reports', `${STRICT}; report-uri https://example.com/csp-reports; report-to csp-endpoint`],
  ];
  for (const [label, policy] of wanted) {
    await page.getByRole('button', { name: label }).click();
    await expect.poll(() => page.locator('#csp-header').textContent()).toBe(`Content-Security-Policy: ${policy}`);
  }
});

test('csp-generate: unclear and wrong input is explained', async ({ page }) => {
  await page.goto(deep({ script_src: 'self https://cdn.example.com' }));
  await expect.poll(() => page.locator('#csp-header').textContent()).toBe("Content-Security-Policy: script-src 'self' https://cdn.example.com");
  await expect(page.locator(notes)).toContainText("written in single quotes: 'self'");
  const out = page.locator('#tool-output');
  await page.fill('#in-script_src', 'https://a.example, https://b.example');
  await expect(out).toContainText('Separate sources with spaces');
  await expect(out).toHaveClass(/error/);
  await page.fill('#in-script_src', 'https');
  await expect(out).toContainText('needs a colon');
  await page.fill('#in-script_src', "* 'unsafe-inline'");
  await expect(page.locator('.csp-warning')).toHaveCount(2);
  await expect(out).not.toHaveClass(/error/);
  await page.fill('#in-script_src', '<img/src=x/onerror=alert(1)>');
  await expect(out).toContainText('is not a source');
  await expect(out.locator('img')).toHaveCount(0);
});

test('csp-generate: the size limit', async ({ page }) => {
  await page.goto(url);
  await fillLarge(page, '#in-directives', `img-src ${'a.example '.repeat(999)}`);
  await expect.poll(() => page.locator('#csp-header').textContent()).toBe('Content-Security-Policy: img-src a.example');
  await fillLarge(page, '#in-directives', `img-src ${'a.example '.repeat(1000)}`);
  await expect(page.locator('#tool-output')).toContainText('At most 10000 bytes');
});
