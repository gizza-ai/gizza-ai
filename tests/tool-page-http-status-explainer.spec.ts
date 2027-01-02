import { test, expect, fillLarge } from './fixtures';

const url = '/tools/http-status-explainer/';
const out = '#tool-output';

// Expected names, headers and sections: RFC 9110 section 15, RFC 6585 section 4 and the IANA
// HTTP Status Code Registry of 2026-12-08.
test('http-status-explainer: code, name and status line', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  await page.fill('#in-query', '405');
  await expect(result).toContainText('405 Method Not Allowed', { timeout: 15000 });
  await expect(result).toContainText('Allow (response): the methods that work; required');
  await expect(result).toContainText('Source: RFC 9110, section 15.5.6, https://www.rfc-editor.org/rfc/rfc9110#section-15.5.6');
  await expect(result).toContainText('IANA registry as of 2026-12-08.');
  await page.fill('#in-query', 'too many requests');
  await expect(result).toContainText('429 Too Many Requests');
  await expect(result).toContainText('Try again: Yes, after waiting as long as Retry-After says.');
  await page.fill('#in-query', 'HTTP/1.1 503');
  await expect(result).toContainText('503 Service Unavailable');
  await expect(result).toContainText('Try again: Yes, if sending it twice does no harm.');
});

test('http-status-explainer: no input lists all codes', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  await expect(result).toContainText('100 Continue', { timeout: 15000 });
  await expect(result).toContainText('511 Network Authentication Required');
  await expect(result).toContainText('522 Connection Timed Out [unofficial: Cloudflare]');
  // 64 registered codes and 30 unofficial ones.
  expect(((await result.textContent()) || '').match(/^\d{3} /gm)).toHaveLength(94);
  await page.fill('#in-query', '520-526');
  await expect(result).not.toContainText('100 Continue');
  expect(((await result.textContent()) || '').match(/^\d{3} /gm)).toHaveLength(7);
});

test('http-status-explainer: deep link with several codes', async ({ page }) => {
  await page.goto(`${url}?${new URLSearchParams({ query: '301, 308' })}`);
  const result = page.locator(out);
  await expect(result).toContainText('301 Moved Permanently', { timeout: 15000 });
  await expect(result).toContainText('may change a POST to GET');
  await expect(result).toContainText('308 Permanent Redirect');
  await expect(result).toContainText('The method does not change');
});

test('http-status-explainer: older names, unknown and unofficial codes', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  await page.fill('#in-query', '413 Payload Too Large');
  await expect(result).toContainText('The current name is "Content Too Large".', { timeout: 15000 });
  await page.fill('#in-query', '404 Gone');
  await expect(result).toContainText('The text next to 404 is the name of 410 Gone.');
  await page.fill('#in-query', '471');
  await expect(result).toContainText('must treat it as 400 Bad Request');
  await page.fill('#in-query', '499');
  await expect(result).toContainText('not an official code; used by nginx, Cloudflare');
  await expect(result).toContainText('Token Required (with Esri ArcGIS)');
  await page.fill('#in-query', 'HTTP/1.1 404 Not Found\nContent-Length: 500');
  await expect(result).toContainText('Read as a copied response');
  await expect(result).not.toContainText('Internal Server Error');
});

test('http-status-explainer: errors and limits', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  await page.fill('#in-query', 'timeout');
  await expect(result).toContainText('can mean 408 Request Timeout, 504 Gateway Timeout', { timeout: 15000 });
  await expect(result).toHaveClass(/error/);
  await page.fill('#in-query', 'Not Fuond');
  await expect(result).toContainText('Did you mean 404 Not Found?');
  await page.fill('#in-query', '1500');
  await expect(result).toContainText('three digits, from 100 to 599');
  const codes = (n: number) => Array.from({ length: n }, (_, i) => 400 + i).join('\n');
  await fillLarge(page, '#in-query', codes(50));
  await expect(result).toContainText('449 Retry With');
  await expect(result).not.toHaveClass(/error/);
  await fillLarge(page, '#in-query', codes(51));
  await expect(result).toContainText('The input has 51 entries. The limit is 50.');
  await fillLarge(page, '#in-query', 'x'.repeat(5001));
  await expect(result).toContainText('The limit is 5000.');
});

test('http-status-explainer: every example works', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  await expect(result).toContainText('100 Continue', { timeout: 15000 });
  for (const [label, text] of [
    ['404', '404 Not Found\n- Meaning'],
    ['429', '429 Too Many Requests\n- Meaning'],
    ['502, 503 and 504', '504 Gateway Timeout\n- Meaning'],
    ['301 or 302?', '307 Temporary Redirect\n- Meaning'],
    ['Cloudflare codes', '526 Invalid SSL Certificate [unofficial: Cloudflare]'],
    ['All codes', '200 OK\n201 Created'],
  ]) {
    await page.getByRole('button', { name: label, exact: true }).click();
    await expect.poll(async () => (await result.textContent()) || '').toContain(text);
  }
});
