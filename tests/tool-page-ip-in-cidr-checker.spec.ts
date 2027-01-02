import { test, expect, fillLarge } from './fixtures';

const url = '/tools/ip-in-cidr-checker/';
const out = '#tool-output';

// Python: ip_address('192.168.1.130') in ip_network('192.168.1.128/26') is True, in 192.168.1.0/25 False.
test('ip-in-cidr-checker: exact text for one address', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  await page.fill('#in-addresses', '192.168.1.130');
  await expect(result).toContainText('Now enter the networks', { timeout: 15000 });
  await page.fill('#in-networks', '192.168.1.0/25\n192.168.1.130/26 lan');
  await expect(result).toContainText('192.168.1.130 is inside', { timeout: 15000 });
  expect(await result.textContent()).toBe(
    [
      '192.168.1.130 is inside 192.168.1.128/26 (lan).',
      '',
      'Addresses',
      '192.168.1.130: inside 192.168.1.128/26 (lan)',
      '',
      'Networks',
      '192.168.1.0/25: no addresses',
      '192.168.1.128/26 (lan): 1 address',
      '   192.168.1.130/26 has host bits set. Used the network that contains it, 192.168.1.128/26.',
    ].join('\n'),
  );
});

test('ip-in-cidr-checker: deep link and the switch for mapped addresses', async ({ page }) => {
  const query = new URLSearchParams({ addresses: '::ffff:192.0.2.1', networks: '192.0.2.0/24', match_mapped: 'false' });
  await page.goto(`${url}?${query}`);
  const result = page.locator(out);
  await expect(result).toContainText('::ffff:192.0.2.1 is not inside 192.0.2.0/24.', { timeout: 15000 });
  await page.check('#in-match_mapped');
  await expect(result).toContainText('::ffff:192.0.2.1 is inside 192.0.2.0/24.');
  await expect(result).toContainText('also tested against the IPv4 networks');
});

test('ip-in-cidr-checker: example chips', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  for (const [name, text] of [
    ['One address, two subnets', '192.168.1.130 is inside 192.168.1.128/26.'],
    ['List with labels', '3 of 4 addresses are inside a listed network, 1 is in none.'],
    ['Private or not', '4 of 5 addresses are inside a listed network, 1 is in none.'],
  ]) {
    await page.getByRole('button', { name, exact: true }).click();
    await expect(result).toContainText(text, { timeout: 15000 });
  }
  await expect(result).toContainText('100.64.0.1: inside 100.64.0.0/10 (carrier NAT)');
});

test('ip-in-cidr-checker: mistakes and unclear input', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  await page.fill('#in-networks', '10.0.0.0/8');
  await page.fill('#in-addresses', '010.1.1.1');
  await expect(result).toContainText('octal (8), others as decimal (10)', { timeout: 15000 });
  await page.fill('#in-addresses', '10.0.0.7\n10.0.0.300\n[2001:db8::1]:443');
  await expect(result).toContainText('1 address could not be read.');
  await expect(result).toContainText('Left out the port 443.');
  for (const [network, text] of [
    ['10.0.0.0/33', '/33 is too long for IPv4'],
    ['10.0.0.0 255.0.255.0', 'not contiguous'],
    ['10.0.0.20-10.0.0.5', 'Did you mean 10.0.0.5-10.0.0.20?'],
    ['10.0.0.5-20', 'Read as the range 10.0.0.5-10.0.0.20.'],
    ['10.0.0.5, 10.0.0.20', 'Write 10.0.0.5-10.0.0.20 for the range'],
  ]) {
    await page.fill('#in-networks', network);
    await expect(result).toContainText(text, { timeout: 15000 });
  }
});

test('ip-in-cidr-checker: limits', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  const list = (n: number) => Array.from({ length: n }, (_, i) => `10.0.${i >> 8}.${i & 255}`).join('\n');
  const nets = Array.from({ length: 2000 }, (_, i) => `10.${i >> 8}.${i & 255}.0/24`).join('\n');
  await fillLarge(page, '#in-networks', nets);
  await fillLarge(page, '#in-addresses', list(5000));
  await expect(result).toContainText('All 5000 addresses are inside a listed network.', { timeout: 30000 });
  await fillLarge(page, '#in-addresses', list(5001));
  await expect(result).toContainText('addresses has more entries than the limit of 5000.', { timeout: 30000 });
});
