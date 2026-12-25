import { test, expect, fillLarge } from './fixtures';

const url = '/tools/vlsm-subnet-planner/';
const out = '#tool-output';
const wait = { timeout: 15000 };

// The VLSM example of Cisco document 13788.
test('vlsm-subnet-planner: exact result', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  await expect(result).toHaveText('');
  await page.fill('#in-network', '192.168.5.0/24');
  await page.fill('#in-hosts', 'netA: 14\nnetB: 28\nnetC: 2\nnetD: 7\nnetE: 28');
  await expect(page.locator('.vlsm-table')).toContainText('netE', wait);
  expect(await result.textContent()).toBe(
    [
      'All 5 subnets fit into 192.168.5.0/24. 100 of 256 addresses used, 156 free.',
      '',
      'Name  Hosts  Subnet           Mask             First host    Last host     Broadcast     Usable',
      'netB  28     192.168.5.0/27   255.255.255.224  192.168.5.1   192.168.5.30  192.168.5.31  30',
      'netE  28     192.168.5.32/27  255.255.255.224  192.168.5.33  192.168.5.62  192.168.5.63  30',
      'netA  14     192.168.5.64/28  255.255.255.240  192.168.5.65  192.168.5.78  192.168.5.79  14',
      'netD  7      192.168.5.80/28  255.255.255.240  192.168.5.81  192.168.5.94  192.168.5.95  14',
      'netC  2      192.168.5.96/30  255.255.255.252  192.168.5.97  192.168.5.98  192.168.5.99  2',
      '',
      'Free space:',
      '- 192.168.5.100/30 (4 addresses)',
      '- 192.168.5.104/29 (8 addresses)',
      '- 192.168.5.112/28 (16 addresses)',
      '- 192.168.5.128/25 (128 addresses)',
    ].join('\n'),
  );
  await expect(page.getByRole('link', { name: 'Download' })).toBeVisible();
});

// 50 + 25% = 62.5, so 63 hosts: one more than a /26 holds. RFC 3021 for the /31.
test('vlsm-subnet-planner: deep link, spare addresses and /31', async ({ page }) => {
  await page.goto(`${url}?${new URLSearchParams({ network: '10.0.0.0/24', hosts: 'Office: 50\nLink: 2', spare_percent: '25', use_31: 'true' })}`);
  const result = page.locator(out);
  await expect(result).toContainText('50 → 63', wait);
  await expect(result).toContainText('10.0.0.0/25');
  await expect(page.locator('#in-use_31')).toBeChecked();
  await expect(result).toContainText(/Link +2 +10\.0\.0\.128\/31 +255\.255\.255\.254 +10\.0\.0\.128 +10\.0\.0\.129 +none +2/);
  await page.uncheck('#in-use_31');
  await expect(result).toContainText('10.0.0.128/29');
  await expect(result).toContainText('write /30 instead of 2');
  await page.fill('#in-spare_percent', '0');
  await expect(result).toContainText('10.0.0.0/26');
  await expect(result).toContainText('10.0.0.64/30');
  for (const [spare, message] of [['0.2', 'Spare addresses: 0.2 could be 0.2% or 20%'], ['1001', 'from 0 to 1000']]) {
    await page.fill('#in-spare_percent', spare);
    await expect(result).toContainText(message);
  }
  await page.fill('#in-spare_percent', '1000');
  await expect(result).toContainText('50 → 550');
});

test('vlsm-subnet-planner: sizes at the boundary and what does not fit', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  await page.fill('#in-network', '192.168.1.0 255.255.255.0');
  for (const [hosts, text] of [
    ['30', '192.168.1.0/27'],
    ['31', '192.168.1.0/26'],
    ['254', '192.168.1.0/24'],
    ['255', 'Does not fit: the subnet has no room in 192.168.1.0/24. It needs 512 addresses, so at least a /23.'],
    ['Sales, 100\nHR, 100\nIT, 100', '- IT: 100 hosts, needs a /25'],
    ['WAN: 3x 2', 'WAN 3  2      192.168.1.8/30'],
    ['Loopback: /32', '192.168.1.0/32'],
  ]) {
    await page.fill('#in-hosts', hosts);
    await expect(result).toContainText(text, wait);
    await expect(result).not.toHaveClass(/error/);
  }
});

test('vlsm-subnet-planner: two readings are refused or named', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  await page.fill('#in-network', '10.0.0.0/16');
  for (const [hosts, message] of [
    ['1,500', 'could be 1500 hosts, or two subnets of 1 and 500'],
    ['VLAN 10', 'Write "VLAN: 10" for the count, or "VLAN 10: 50"'],
    ['3 VLANs', 'could be a number of subnets or of hosts'],
    ['64 addresses', 'or "/26" for 64 in all'],
    ['Sales:50 HR:20', 'looks like more than one subnet'],
    ['0', 'at least 1'],
    ['Sales', 'has no host count'],
  ]) {
    await page.fill('#in-hosts', hosts);
    await expect(result).toContainText(message, wait);
    await expect(result).toHaveClass(/error/);
  }
  await page.fill('#in-hosts', '500,200,50,10');
  await expect(result).toContainText('500,200,50,10 was read as 4 subnets');
  for (const [network, message] of [
    ['10.0.0.0', 'has no size'],
    ['2001:db8::/32', 'Only IPv4'],
    ['10.0.0.0/0.0.0.255', 'wildcard mask. Write /24'],
  ]) {
    await page.fill('#in-network', network);
    await expect(result).toContainText(message);
  }
  await page.fill('#in-network', '10.0.5.7/16');
  await expect(result).toContainText('so the network 10.0.0.0/16 that contains it was used');
});

test('vlsm-subnet-planner: 500 subnets, one more is refused', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  await page.fill('#in-network', '10.0.0.0/8');
  const lines = Array.from({ length: 501 }, (_, i) => `Büro ${i}: 20`);
  await fillLarge(page, '#in-hosts', lines.slice(0, 500).join('\n'));
  await expect(result).toContainText('All 500 subnets fit', wait);
  await fillLarge(page, '#in-hosts', lines.join('\n'));
  await expect(result).toContainText('more than 500 subnets', wait);
});

// The page prints a link as an example, with the /31 option on; it must work as it is.
test('vlsm-subnet-planner: the printed example link works', async ({ page }) => {
  await page.goto(url);
  const link = (await page.locator('pre').allTextContents()).find((t) => t.includes('/tools/vlsm-subnet-planner/?'));
  await page.goto(link!.slice(link!.indexOf('/tools/')).trim());
  await expect(page.locator(out)).toContainText('All 4 subnets fit into 192.168.1.0/24. 226 of 256 addresses used, 30 free.', wait);
});

test('vlsm-subnet-planner: example chips and Reset', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  for (const [label, text] of [
    ['Small office', '192.168.1.224/30'],
    ['Company with three router links', 'All 7 subnets fit into 10.0.0.0/16.'],
    ['Too small', '- Guests: 50 hosts, needs a /26'],
  ]) {
    await page.getByRole('button', { name: label }).click();
    await expect(result).toContainText(text, wait);
    await expect(result).not.toHaveClass(/error/);
  }
  await page.getByRole('button', { name: 'Reset' }).click();
  await expect(result).toBeEmpty();
  await expect(page.locator('#in-hosts')).toHaveValue('');
});
