import { test, expect, fillLarge } from './fixtures';
import type { Page } from '@playwright/test';

const url = '/tools/dmarc-record-generator/';
const out = '#tool-output';
const value = '#dmarc-value';
const zone = '#dmarc-zone';

async function choose(page: Page, fields: Record<string, string>) {
  for (const [name, option] of Object.entries(fields)) await page.selectOption(`#in-${name}`, option);
}

// RFC 9989, appendix B.2.3: the record, and the one that the third party must publish.
test('dmarc-record-generator: example of RFC 9989', async ({ page }) => {
  await page.goto(url);
  await page.fill('#in-domain', 'example.com');
  await page.fill('#in-aggregate_reports', 'dmarc-feedback@example.com');
  await page.fill('#in-failure_reports', 'auth-reports@thirdparty.example.net');
  await expect(page.locator(value)).toHaveText('v=DMARC1; p=none; rua=mailto:dmarc-feedback@example.com; ruf=mailto:auth-reports@thirdparty.example.net', { timeout: 15000 });
  await expect(page.locator('#dmarc-name')).toHaveText('_dmarc.example.com');
  await expect(page.locator(zone)).toHaveText('_dmarc.example.com. 3600 IN TXT "v=DMARC1; p=none; rua=mailto:dmarc-feedback@example.com; ruf=mailto:auth-reports@thirdparty.example.net"');
  await expect(page.locator('#dmarc-authorization-1')).toHaveText('example.com._report._dmarc.thirdparty.example.net. 3600 IN TXT "v=DMARC1;"');
  await expect(page.locator('#dmarc-authorization-2')).toHaveCount(0);
  await expect(page.locator('#dmarc-step-3')).toContainText('v=DMARC1; p=reject; rua=');
  await page.fill('#in-domain', '');
  await expect(page.locator(out)).toHaveText('');
});

test('dmarc-record-generator: every option', async ({ page }) => {
  await page.goto(url);
  await page.fill('#in-domain', 'Example.COM.');
  await choose(page, { policy: 'reject', subdomain_policy: 'quarantine', nonexistent_subdomain_policy: 'reject', dkim_alignment: 'strict', spf_alignment: 'strict', failure_options: '1:d:s' });
  await page.fill('#in-aggregate_reports', 'a!b@example.com\nc@example.com');
  await page.fill('#in-failure_reports', 'f@example.com');
  await page.check('#in-test_mode');
  await page.fill('#in-percentage', '0');
  await expect(page.locator(value)).toHaveText('v=DMARC1; p=reject; sp=quarantine; np=reject; adkim=s; aspf=s; rua=mailto:a%21b@example.com,mailto:c@example.com; ruf=mailto:f@example.com; fo=1:d:s; t=y; pct=0', { timeout: 15000 });
  await expect(page.locator('.dmarc-summary')).toHaveText('TXT record for _dmarc.example.com. Policy for mail that fails DMARC: quarantine, for subdomains none, for subdomains that do not exist quarantine, one level lower than written because of test mode.');
  await expect(page.locator('#dmarc-step-3')).toHaveText('v=DMARC1; p=reject; sp=quarantine; np=reject; adkim=s; aspf=s; rua=mailto:a%21b@example.com,mailto:c@example.com; ruf=mailto:f@example.com; fo=1:d:s');
  // A cleared pct field leaves the tag out.
  await page.fill('#in-percentage', '');
  await page.uncheck('#in-test_mode');
  await expect(page.locator(value)).toHaveText(/; fo=1:d:s$/);
});

test('dmarc-record-generator: deep link and example link', async ({ page }) => {
  await page.goto(`${url}?${new URLSearchParams({ domain: 'blue.example.com', policy: 'quarantine', aggregate_reports: 'reports@red.example.net', test_mode: 'true' })}`);
  await expect(page.locator(value)).toHaveText('v=DMARC1; p=quarantine; rua=mailto:reports@red.example.net; t=y', { timeout: 15000 });
  await expect(page.locator('#dmarc-authorization-1')).toContainText('blue.example.com._report._dmarc.red.example.net.');
  await page.goto(url);
  const link = (await page.locator('.tool-cli-code').filter({ hasText: /\/tools\/.*\?/ }).textContent()) ?? '';
  await page.goto(link.trim().slice(link.trim().indexOf('/tools/')));
  await expect(page.locator(value)).toContainText('v=DMARC1; p=', { timeout: 15000 });
});

test('dmarc-record-generator: example chips replace each other', async ({ page }) => {
  await page.goto(url);
  for (const [name, text] of [
    ['First step: monitor', 'v=DMARC1; p=none; rua=mailto:dmarc@example.com'],
    ['Full protection', 'v=DMARC1; p=reject; rua=mailto:dmarc@example.com'],
    ['Reports to a service', 'v=DMARC1; p=quarantine; np=reject; rua=mailto:dmarc@example.com,mailto:example@reports.example.net'],
    ['Test run of reject', 'v=DMARC1; p=reject; rua=mailto:dmarc@example.com; t=y; pct=0'],
    ['Domain that sends no mail', 'v=DMARC1; p=reject; adkim=s; aspf=s'],
    ['First step: monitor', 'v=DMARC1; p=none; rua=mailto:dmarc@example.com'],
  ]) {
    await page.getByRole('button', { name, exact: true }).click();
    await expect(page.locator(value)).toHaveText(text, { timeout: 15000 });
  }
});

test('dmarc-record-generator: the copy button copies only the value', async ({ page, context }) => {
  await context.grantPermissions(['clipboard-read', 'clipboard-write']);
  await page.goto(url);
  await page.fill('#in-domain', 'example.com');
  await expect(page.locator(value)).toHaveText('v=DMARC1; p=none', { timeout: 15000 });
  await page.getByRole('button', { name: 'Copy: Value', exact: true }).click();
  await expect.poll(() => page.evaluate(() => navigator.clipboard.readText())).toBe('v=DMARC1; p=none');
  await expect(page.locator('#tool-copy-output')).toHaveCount(0);
});

test('dmarc-record-generator: two readings are refused or named', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  for (const [domain, text] of [
    ['jane@example.com', 'is an email address'],
    ['https://example.com', 'is a web address'],
    ['example.com, example.org', 'make them one at a time'],
    ['example', 'the ending is missing'],
    ['straße.de', 'strasse.de, which is a different domain'],
    ['www.example.com', 'If your addresses end in @example.com, enter example.com instead'],
    ['_dmarc.example.com', 'read as the domain `example.com`'],
  ]) {
    await page.fill('#in-domain', domain);
    await expect(result).toContainText(text, { timeout: 15000 });
  }
  await page.fill('#in-domain', 'example.com');
  for (const [list, text] of [
    ['dmarc,reports@example.com', 'If a comma is part of an address'],
    ['a%2Cb@example.com', 'can be read in two ways'],
    ['dmarc@example.com!10m', 'RFC 9989 dropped these limits'],
    ['dmarc@gmail.com', 'will probably not arrive'],
    ['A@example.com a@example.com', 'twice, apart from capital letters'],
  ]) {
    await page.fill('#in-aggregate_reports', list);
    await expect(result).toContainText(text, { timeout: 15000 });
  }
});

test('dmarc-record-generator: limits', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  await page.fill('#in-domain', 'example.com');
  const list = Array.from({ length: 10 }, (_, i) => `a${i}@reports.example.com`);
  await page.fill('#in-aggregate_reports', list.join('\n'));
  await expect(page.locator(value)).toContainText('mailto:a9@reports.example.com', { timeout: 15000 });
  // Over 255 characters: quoted parts, which give the value again when joined.
  const line = (await page.locator(zone).textContent()) ?? '';
  const parts = [...line.matchAll(/"([^"]*)"/g)].map((m) => m[1]);
  expect(parts.length).toBe(2);
  expect(parts.join('')).toBe(await page.locator(value).textContent());
  expect(Math.max(...parts.map((p) => p.length))).toBeLessThanOrEqual(255);
  await page.fill('#in-aggregate_reports', [...list, 'b@example.com'].join('\n'));
  await expect(result).toContainText('more than 10 addresses', { timeout: 15000 });
  await fillLarge(page, '#in-aggregate_reports', 'a@example.com,'.repeat(400));
  await expect(result).toContainText('more than 5000 characters', { timeout: 15000 });
});
