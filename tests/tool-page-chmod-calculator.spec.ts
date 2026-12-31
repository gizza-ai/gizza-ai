import { test, expect, fillLarge } from './fixtures';

const url = '/tools/chmod-calculator/';
const out = '#tool-output';

// 754 is -rwxr-xr--: GNU coreutils 9.7, chmod and stat -c '%a %A'.
test('chmod-calculator: octal and letters', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  await expect(result).toBeEmpty();
  await page.fill('#in-mode', '754');
  await expect(result).toContainText('Letters: rwxr-xr--', { timeout: 15000 });
  expect((await result.textContent())?.trim()).toBe(`Octal: 754 (or 0754)
Letters: rwxr-xr--
In ls -l: -rwxr-xr--

Command: chmod 754 FILE
Same with letters: chmod u=rwx,g=rx,o=r FILE

Owner (u): rwx, 7 = 4 + 2 + 1
Group (g): r-x, 5 = 4 + 1
Others (o): r--, 4

Bits that are set
0400 owner read: read the contents (directory: list the names inside)
0200 owner write: change the contents (directory: create, rename and delete files inside, if execute is set too)
0100 owner execute: run it as a program (directory: enter it and reach the files inside)
0040 group read: read the contents (directory: list the names inside)
0010 group execute: run it as a program (directory: enter it and reach the files inside)
0004 others read: read the contents (directory: list the names inside)

Not set: setuid, setgid, sticky, group write, others write, others execute`);
  await page.fill('#in-mode', 'rwSr-sr-T');
  await expect(result).toContainText('Octal: 7654');
  await page.fill('#in-mode', 'drwxr-sr-x 2 ann staff 4096 Jan 1 12:00 café');
  await expect(result).toContainText('Octal: 2755');
  await expect(result).toContainText('chmod 2755 DIRECTORY');
});

// 664 with u+x,go-w is 744; a+X makes 644 755 on a directory; +w depends on the umask: GNU chmod 9.7.
test('chmod-calculator: changes', async ({ page }) => {
  await page.goto(`${url}?mode=664&change=u%2Bx%2Cgo-w`);
  const result = page.locator(out);
  await expect(result).toContainText('Octal: 744', { timeout: 15000 });
  await expect(result).toContainText('u+x gives 764 (rwxrw-r--): adds owner execute');
  await expect(result).toContainText('go-w gives 744 (rwxr--r--): removes group write');
  await page.fill('#in-mode', '644');
  await page.fill('#in-change', 'a+X');
  await expect(result).toContainText('For a directory the result is 755');
  await page.selectOption('#in-file_type', 'directory');
  await expect(result).toContainText('Octal: 755');
  await page.selectOption('#in-file_type', 'file');
  await expect(result).toContainText('Octal: 644');
  await page.fill('#in-change', '+w');
  await expect(result).toContainText('here 022, which holds back group write, others write');
  await page.fill('#in-umask', '000');
  await expect(result).toContainText('Octal: 666');
});

test('chmod-calculator: tick boxes', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  const mode = page.locator('#in-mode');
  const box = (name: string) => page.getByRole('checkbox', { name, exact: true });
  await box('Owner Read').check();
  await expect(mode).toHaveValue('400');
  await expect(result).toContainText('Octal: 400', { timeout: 15000 });
  await page.fill('#in-mode', 'drwxr-xr-x');
  await expect(box('Group Execute')).toBeChecked();
  await expect(box('Group Write')).not.toBeChecked();
  await box('Setgid').check();
  await expect(mode).toHaveValue('drwxr-sr-x');
  await expect(result).toContainText('Octal: 2755');
  await box('Others Execute').uncheck();
  await expect(result).toContainText('Octal: 2754');
  await page.getByRole('button', { name: 'rwsr-xr-x (setuid)' }).click();
  await expect(box('Setuid')).toBeChecked();
  await expect(box('Setgid')).not.toBeChecked();
  await page.click('#tool-reset');
  await expect(mode).toHaveValue('');
  await expect(box('Setuid')).not.toBeChecked();
});

test('chmod-calculator: unclear and wrong input', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  for (const [mode, change, text] of [
    ['75', '', '075, not 750'],
    ['420', '', 'If it is a decimal number'],
    ['493', '', 'the mode is 755 in octal'],
    ['r-x', '', 'only one class (octal digit 5)'],
    ['-rwxr-xr-', '', 'one permission letter is missing'],
    ['1,755', '', 'separator'],
    ['u+x', '', 'Put it in change'],
    ['777', 'g=r-x', 'write g=rx'],
    ['644', 'u+x go-w', 'Separate the clauses of a change with commas'],
    ['', 'u+x', 'Enter a mode'],
  ]) {
    await page.fill('#in-mode', mode);
    await page.fill('#in-change', change);
    await expect(result).toContainText(text, { timeout: 15000 });
  }
});

test('chmod-calculator: examples and length limits', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  for (const [label, text] of [
    ['754', 'Letters: rwxr-xr--'],
    ['rwsr-xr-x (setuid)', 'Octal: 4755'],
    ['Shared directory 1777', 'In ls -l: drwxrwxrwt'],
    ['664, then u+x,go-w', 'Octal: 744'],
    ['Directory from 700, then a+rX', 'Octal: 755'],
  ]) {
    await page.getByRole('button', { name: label, exact: true }).click();
    await expect(result).toContainText(text, { timeout: 15000 });
  }
  await page.click('#tool-reset');
  await fillLarge(page, '#in-mode', `-rw-r--r-- ${'é'.repeat(989)}`);
  await expect(result).toContainText('Octal: 644');
  await fillLarge(page, '#in-mode', `-rw-r--r-- ${'é'.repeat(990)}`);
  await expect(result).toContainText('1001 characters; the limit is 1000');
});
