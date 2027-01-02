import { test, expect, fillLarge } from './fixtures';

const url = '/tools/spf-record-generator/';
const out = '#tool-output';
const value = '#spf-value';
const zone = '#spf-zone';

// https://learn.microsoft.com/en-us/defender-office-365/email-authentication-spf-configure:
// an own server and Microsoft 365.
test('spf-record-generator: example of Microsoft', async ({ page }) => {
  await page.goto(url);
  await page.fill('#in-domain', 'contoso.com');
  await page.check('#in-microsoft_365');
  await page.fill('#in-ip_addresses', '192.168.0.10');
  await page.selectOption('#in-ending', 'fail');
  await expect(page.locator(value)).toHaveText('v=spf1 ip4:192.168.0.10 include:spf.protection.outlook.com -all', { timeout: 15000 });
  await expect(page.locator('#spf-name')).toHaveText('contoso.com');
  await expect(page.locator(zone)).toHaveText('contoso.com. 3600 IN TXT "v=spf1 ip4:192.168.0.10 include:spf.protection.outlook.com -all"');
  await expect(page.locator('.spf-warnings')).toContainText('private address');
  await expect(page.locator('.spf-lookups')).toContainText('at least 1 of 10');
  await expect(page.locator('.spf-tags')).toContainText('fail for every sender that no earlier term matched');
  // Without a domain the name is @; without any input there is no result.
  await page.fill('#in-domain', '');
  await expect(page.locator(zone)).toHaveText(/^@ 3600 IN TXT "v=spf1 /);
  await page.uncheck('#in-microsoft_365');
  await page.fill('#in-ip_addresses', '');
  await page.selectOption('#in-ending', 'auto');
  await expect(page.locator(out)).toHaveText('');
});

test('spf-record-generator: every kind of sender and every ending', async ({ page }) => {
  await page.goto(url);
  await page.fill('#in-domain', 'Example.COM.');
  for (const box of ['use_mx', 'use_a', 'google_workspace', 'microsoft_365']) await page.check(`#in-${box}`);
  await page.fill('#in-includes', '_spf.example.net\ninclude:spf.example.org');
  await page.fill('#in-ip_addresses', '192.0.2.5/24\n2001:db8::/32');
  await page.fill('#in-hosts', 'relay.example.com');
  const senders = 'v=spf1 ip4:192.0.2.0/24 ip6:2001:db8::/32 a mx a:relay.example.com include:_spf.google.com include:spf.protection.outlook.com include:_spf.example.net include:spf.example.org';
  for (const [ending, sign] of [['auto', '~all'], ['fail', '-all'], ['neutral', '?all'], ['allow_everyone', '+all'], ['softfail', '~all']]) {
    await page.selectOption('#in-ending', ending);
    await expect(page.locator(value)).toHaveText(`${senders} ${sign}`, { timeout: 15000 });
  }
  await expect(page.locator('.spf-notes')).toContainText('read as the whole network 192.0.2.0/24');
  await page.selectOption('#in-ending', 'auto');
  await page.fill('#in-redirect', 'example.net');
  await expect(page.locator(value)).toHaveText(`${senders} redirect=example.net`);
  await page.fill('#in-redirect', '');
  await page.uncheck('#in-use_a');
  await expect(page.locator(value)).toHaveText(`${senders.replace(' a mx ', ' mx ')} ~all`);
});

test('spf-record-generator: deep link and example link', async ({ page }) => {
  await page.goto(`${url}?${new URLSearchParams({ domain: 'example.com', use_mx: 'true', existing_record: 'v=spf1 a -all' })}`);
  await expect(page.locator(value)).toHaveText('v=spf1 a mx -all', { timeout: 15000 });
  await page.goto(url);
  const link = (await page.locator('.tool-cli-code').filter({ hasText: /\/tools\/.*\?/ }).textContent()) ?? '';
  await page.goto(link.trim().slice(link.trim().indexOf('/tools/')));
  await expect(page.locator(value)).toHaveText('v=spf1 mx ip4:192.0.2.10 ip4:198.51.100.0/24 ip6:2001:db8::/32 a a:mail.example.com include:_spf.google.com include:spf.protection.outlook.com include:_spf.example.net redirect=_spf.example.org', { timeout: 15000 });
});

test('spf-record-generator: example chips replace each other', async ({ page }) => {
  await page.goto(url);
  for (const [name, text] of [
    ['Google Workspace', 'v=spf1 include:_spf.google.com ~all'],
    ['Microsoft 365 and a newsletter service', 'v=spf1 include:spf.protection.outlook.com include:_spf.example.net ~all'],
    ['Own mail servers', 'v=spf1 ip4:192.0.2.10 ip6:2001:db8::/48 mx -all'],
    ['Add a service to a record', 'v=spf1 mx include:_spf.google.com include:_spf.example.net ~all'],
    ['Domain that sends no mail', 'v=spf1 -all'],
    ['Google Workspace', 'v=spf1 include:_spf.google.com ~all'],
  ]) {
    await page.getByRole('button', { name, exact: true }).click();
    await expect(page.locator(value)).toHaveText(text, { timeout: 15000 });
  }
});

test('spf-record-generator: two existing records become one', async ({ page }) => {
  await page.goto(url);
  await page.fill('#in-domain', 'example.com');
  await page.fill('#in-existing_record', 'example.com. 300 IN TXT "v=spf1 mx ~all"\nexample.com. 300 IN TXT "v=spf1 include:_spf.google.com ~all"');
  await expect(page.locator(value)).toHaveText('v=spf1 mx include:_spf.google.com ~all', { timeout: 15000 });
  await expect(page.locator(out)).toContainText('Delete all the existing SPF records');
});

test('spf-record-generator: the copy button copies only the value', async ({ page, context }) => {
  await context.grantPermissions(['clipboard-read', 'clipboard-write']);
  await page.goto(url);
  await page.fill('#in-domain', 'example.com');
  await page.check('#in-use_mx');
  await expect(page.locator(value)).toHaveText('v=spf1 mx ~all', { timeout: 15000 });
  await page.getByRole('button', { name: 'Copy: Value', exact: true }).click();
  await expect.poll(() => page.evaluate(() => navigator.clipboard.readText())).toBe('v=spf1 mx ~all');
  await expect(page.locator('#tool-copy-output')).toHaveCount(0);
});

test('spf-record-generator: two readings are refused or named', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  await page.fill('#in-domain', 'example.com');
  await expect(result).toContainText('choose "The domain sends no mail"', { timeout: 15000 });
  for (const [field, text, message] of [
    ['ip_addresses', '192.0.2.1-192.0.2.9', 'looks like a range'],
    ['ip_addresses', '192.0.2.0 255.255.255.0', 'network mask'],
    ['ip_addresses', '192.0.2.0', 'one single address, not as a network'],
    ['ip_addresses', 'mail.example.com', 'Use "Names of other servers"'],
    ['hosts', 'mail.example.com/24', 'has a slash'],
    ['includes', 'mail.example.com', 'If it is the name of one of your servers'],
    ['includes', 'Google', 'turn on "Google Workspace"'],
    ['existing_record', 'v=spf1 mx -all include:_spf.google.com', 'move it in front of -all if it should'],
    ['existing_record', 'v=spf1 mx +all', 'ends in +all'],
  ]) {
    await page.fill(`#in-${field}`, text);
    await expect(result).toContainText(message, { timeout: 15000 });
    await page.fill(`#in-${field}`, '');
  }
  await page.check('#in-use_mx');
  await page.fill('#in-domain', 'https://www.example.com/shop');
  await expect(result).toContainText('If yours end in @example.com, enter example.com', { timeout: 15000 });
  await page.selectOption('#in-mode', 'no_mail');
  await expect(result).toContainText('Change one of them', { timeout: 15000 });
});

test('spf-record-generator: limits', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  await page.fill('#in-domain', 'example.com');
  const list = Array.from({ length: 30 }, (_, i) => `192.0.2.${i + 100}`);
  await page.fill('#in-ip_addresses', list.join('\n'));
  await expect(page.locator(value)).toContainText('ip4:192.0.2.129 ~all', { timeout: 15000 });
  await expect(page.locator('.spf-warnings')).toContainText('together with the name');
  // Over 255 characters: quoted parts, which give the value again when joined.
  const line = (await page.locator(zone).textContent()) ?? '';
  const parts = [...line.matchAll(/"([^"]*)"/g)].map((m) => m[1]);
  expect(parts.length).toBe(2);
  expect(parts.join('')).toBe(await page.locator(value).textContent());
  expect(Math.max(...parts.map((p) => p.length))).toBeLessThanOrEqual(255);
  await page.fill('#in-ip_addresses', [...list, '192.0.2.1'].join('\n'));
  await expect(result).toContainText('31 terms, but this tool allows at most 30', { timeout: 15000 });
  await fillLarge(page, '#in-ip_addresses', '192.0.2.1,'.repeat(501));
  await expect(result).toContainText('more than 5000 characters', { timeout: 15000 });
  await page.fill('#in-ip_addresses', '');
  await page.fill('#in-includes', Array.from({ length: 11 }, (_, i) => `p${i}.example.net`).join(' '));
  await expect(result).toContainText('at least 11 DNS lookups, but only 10 are allowed', { timeout: 15000 });
});
