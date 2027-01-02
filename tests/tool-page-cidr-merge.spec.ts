import { test, expect, fillLarge } from './fixtures';

const url = '/tools/cidr-merge/';
const out = '#tool-output';

// Python: collapse_addresses gives 10.0.0.0/23 and 10.0.2.0/24.
test('cidr-merge: exact list, summary and overlaps', async ({ page }) => {
  await page.goto(url);
  await page.fill('#in-networks', '10.0.0.0/24\n10.0.1.0/24\n10.0.2.0/24\n10.0.1.128/25\n10.0.0.300');
  await expect(page.locator('.cm-summary')).toHaveText(
    '4 entries became 2 CIDR blocks with 768 IPv4 addresses. Found 1 entry inside another. 1 entry could not be read and is missing from the result.',
    { timeout: 15000 },
  );
  expect(await page.locator('.cm-list').textContent()).toBe('10.0.0.0/23\n10.0.2.0/24');
  expect(await page.locator('.cm-details').textContent()).toBe(
    'Not read\nLine 5, "10.0.0.300": 300 in the address is above 255.\n\nDuplicates and overlaps\nLine 4: 10.0.1.128/25 is inside 10.0.1.0/24 on line 2',
  );
});

// Python: list(ip_network('10.0.0.0/8').address_exclude(ip_network('10.1.0.0/16'))), sorted.
test('cidr-merge: subtract, formats and the loose block', async ({ page }) => {
  const query = new URLSearchParams({ networks: '10.0.0.0/8', subtract: '10.1.0.0/16' });
  await page.goto(`${url}?${query}`);
  const list = page.locator('.cm-list');
  await expect(list).toContainText('10.128.0.0/9', { timeout: 15000 });
  expect(await list.textContent()).toBe(
    ['10.0.0.0/16', '10.2.0.0/15', '10.4.0.0/14', '10.8.0.0/13', '10.16.0.0/12', '10.32.0.0/11', '10.64.0.0/10', '10.128.0.0/9'].join('\n'),
  );
  await page.selectOption('#in-format', 'range');
  await expect(list).toContainText('10.2.0.0-10.255.255.255');
  expect(await list.textContent()).toBe('10.0.0.0-10.0.255.255\n10.2.0.0-10.255.255.255');
  await page.check('#in-show_supernet');
  await expect(page.locator(out)).toContainText('10.0.0.0/8: also covers 65,536 addresses that are not in the result');
  await page.selectOption('#in-format', 'addresses');
  await expect(page.locator(out)).toContainText('the limit is 65536');
});

test('cidr-merge: example chips', async ({ page }) => {
  await page.goto(url);
  for (const [name, text] of [
    ['Blocks that join', '4 entries became 2 CIDR blocks with 768 IPv4 addresses.'],
    ['Everything except private networks', '1 entry minus 3 entries became 31 CIDR blocks'],
    ['Range to single addresses', '10 IPv4 addresses and 4 IPv6 addresses'],
  ]) {
    await page.getByRole('button', { name, exact: true }).click();
    await expect(page.locator('.cm-summary')).toContainText(text, { timeout: 15000 });
  }
  expect((await page.locator('.cm-list').textContent())?.split('\n').slice(4, 6)).toEqual(['192.168.1.254', '192.168.2.1']);
});

test('cidr-merge: unclear and wrong input', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  for (const [text, want] of [
    ['10.0.0.5/24', 'was read as the network 10.0.0.0/24'],
    ['10.0.0.5-20', 'was read as the range 10.0.0.5-10.0.0.20'],
    ['010.0.0.1', 'octal'],
    ['10.0.0.0, 10.0.0.255', 'write 10.0.0.0/24 or 10.0.0.0-10.0.0.255'],
    ['10.0.0.0/8 except 10.1.0.0/16', 'in subtract'],
    ['::ffff:10.0.0.0/104', 'stays IPv6'],
    ['pass in from 10.0.0.1 to 10.0.0.9', 'a source and a destination'],
    ['1.0.1.0,1.0.3.255', 'write 1.0.1.0-1.0.3.255'],
    ['10.0.0.1-3,5', 'such as 10.0.0.5'],
    ['10.0.0.0/-1', 'from 0 to 32'],
  ]) {
    await page.fill('#in-networks', text);
    await expect(result).toContainText(want, { timeout: 15000 });
  }
});

// tcpdump writes src > dst, Docker host:80-90, and BSD ifconfig 0xffffff00 for 255.255.255.0.
test('cidr-merge: arrows, ports and hexadecimal masks', async ({ page }) => {
  await page.goto(url);
  for (const [text, list, remark] of [
    ['10.0.0.1 -> 10.0.0.9', '10.0.0.1/32\n10.0.0.9/32', 'was not read as a range'],
    ['10.0.0.1:80-90', '10.0.0.1/32', 'The ports 80-90 were left out.'],
    ['192.168.1.10 netmask 0xffffff00', '192.168.1.0/24', 'the netmask 255.255.255.0'],
  ]) {
    await page.fill('#in-networks', text);
    await expect(page.locator('.cm-details')).toContainText(remark, { timeout: 15000 });
    expect(await page.locator('.cm-list').textContent()).toBe(list);
    await expect(page.locator('.cm-summary')).toContainText('on how entries were read.');
  }
});

test('cidr-merge: limits and the saved list', async ({ page }) => {
  await page.goto(url);
  // On one line: the browser's text field itself takes half a minute for 50,000 lines.
  const hosts = (n: number) => Array.from({ length: n }, (_, i) => `10.${i >> 15}.${(i >> 7) & 255}.${(i & 127) * 2}`).join(' ');
  await fillLarge(page, '#in-networks', hosts(50000));
  await expect(page.locator('.cm-summary')).toContainText('50,000 entries became 50,000 CIDR blocks', { timeout: 30000 });
  await fillLarge(page, '#in-networks', hosts(50001));
  await expect(page.locator(out)).toContainText('networks has more than 50000 entries', { timeout: 30000 });
  await page.fill('#in-networks', '192.168.0.0/24\n192.168.1.0/24');
  await expect(page.locator('.cm-summary')).toContainText('2 entries became 1 CIDR block', { timeout: 15000 });
  const [download] = await Promise.all([page.waitForEvent('download'), page.getByRole('link', { name: 'Download list' }).click()]);
  expect(download.suggestedFilename()).toBe('cidr-merge.txt');
});
