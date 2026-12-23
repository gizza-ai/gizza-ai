import { test, expect, fillLarge } from './fixtures';
import { readFile } from 'node:fs/promises';

const url = '/tools/punnett-square/';
const out = '#tool-output';
const picture = '.ps-picture img';

// OpenStax Biology 2e, 12.2: Yy x Yy gives YY:Yy:yy 1:2:1 and 3 yellow : 1 green
test('punnett-square: exact result and picture', async ({ page }) => {
  await page.goto(url);
  await expect(page.locator(picture)).toBeHidden();
  await page.fill('#in-parent1', 'Yy');
  await page.fill('#in-parent2', 'yY');
  await page.fill('#in-traits', 'Y=yellow, y=green');
  await expect(page.locator(out)).toContainText('green', { timeout: 15000 });
  expect(await page.locator(out).textContent()).toBe(
    [
      'Yy × Yy',
      'Phenotype ratio: 3:1',
      'Genotype ratio: 1:2:1',
      '',
      'Phenotype  Squares  Chance',
      'yellow      3 of 4     75%',
      'green       1 of 4     25%',
      '',
      'Genotype  Squares  Chance',
      'YY         1 of 4     25%',
      'Yy         2 of 4     50%',
      'yy         1 of 4     25%',
      '',
      'Punnett square (Parent 1 across the top, parent 2 down the side)',
      '    Y   y',
      'Y  YY  Yy',
      'y  Yy  yy',
      '',
      'Note: Y is dominant over y, so YY and Yy look the same.',
    ].join('\n'),
  );
  await expect(page.locator(picture)).toBeVisible();
  await expect.poll(() => page.locator(picture).evaluate((el: HTMLImageElement) => el.naturalWidth)).toBeGreaterThan(200);
  const [download] = await Promise.all([page.waitForEvent('download'), page.getByText('Download picture (SVG)').click()]);
  expect(download.suggestedFilename()).toBe('punnett-square.svg');
  const svg = await readFile(await download.path(), 'utf8');
  expect(svg).toContain('yellow: 3 of 4 (75%)');
  expect(svg.match(/fill="#fde68a" stroke/g)).toHaveLength(4); // three squares and the legend
});

// Wikipedia, "Dihybrid cross": genotypes 1:2:1:2:4:2:1:2:1, phenotypes 9:3:3:1
test('punnett-square: deep link sets every option', async ({ page }) => {
  const query = new URLSearchParams({
    parent1: 'RrYy',
    parent2: 'YyRr',
    traits: 'R=round, r=wrinkled, Y=yellow, y=green',
    dominance: 'complete',
    format: 'csv',
  });
  await page.goto(`${url}?${query}`);
  await expect(page.locator(out)).toContainText('type,offspring', { timeout: 15000 });
  expect(await page.locator(out).textContent()).toBe(
    [
      'type,offspring,squares,total,percent',
      'phenotype,"round, yellow",9,16,56.25',
      'phenotype,"round, green",3,16,18.75',
      'phenotype,"wrinkled, yellow",3,16,18.75',
      'phenotype,"wrinkled, green",1,16,6.25',
      'genotype,RRYY,1,16,6.25',
      'genotype,RRYy,2,16,12.5',
      'genotype,RRyy,1,16,6.25',
      'genotype,RrYY,2,16,12.5',
      'genotype,RrYy,4,16,25',
      'genotype,Rryy,2,16,12.5',
      'genotype,rrYY,1,16,6.25',
      'genotype,rrYy,2,16,12.5',
      'genotype,rryy,1,16,6.25',
    ].join('\n'),
  );
});

test('punnett-square: example chips replace each other', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  const chip = (name: string) => page.getByRole('button', { name }).click();
  await chip('One gene');
  await expect(result).toContainText('Phenotype ratio: 3:1', { timeout: 15000 });
  await chip('Two genes (9:3:3:1)');
  await expect(result).toContainText('Phenotype ratio: 9:3:3:1');
  // OpenStax Biology 2e, 12.2: red:pink:white is 1:2:1
  await chip('Incomplete dominance');
  await expect(result).toContainText('Phenotype ratio: 1:2:1');
  await expect(result).toContainText(/pink\s+2 of 4\s+50%/);
  // Wikipedia, "ABO blood group system": groups O, A, B or AB
  await chip('Blood groups');
  for (const group of ['A', 'B', 'AB', 'O']) await expect(result).toContainText(new RegExp(`blood group ${group}\\s+1 of 4\\s+25%`));
  // OpenStax Biology 2e, figure 12.13: half of the sons of a carrier are affected
  await chip('X-linked: hemophilia');
  await expect(result).toContainText(/male, hemophilia\s+1 of 4\s+25%\s+50% of sons/);
  await expect(result).toContainText(/female, carrier\s+1 of 4\s+25%\s+50% of daughters/);
  // OpenStax Biology 2e, 12.3
  await chip('Three genes');
  await expect(result).toContainText('Phenotype ratio: 27:9:9:9:3:3:3:1');
});

test('punnett-square: dominance and Markdown', async ({ page }) => {
  await page.goto(`${url}?parent1=Rr&parent2=Rr`);
  const result = page.locator(out);
  await expect(result).toContainText('Phenotype ratio: 3:1', { timeout: 15000 });
  for (const [mode, ratio] of [['incomplete', '1:2:1'], ['complete', '3:1'], ['codominant', '1:2:1']]) {
    await page.selectOption('#in-dominance', mode);
    await expect(result).toContainText(`Phenotype ratio: ${ratio}`);
  }
  await page.selectOption('#in-format', 'markdown');
  await expect(result).toContainText('| Rr | 2 of 4 | 50% |');
});

test('punnett-square: errors say how to fix the input', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  await page.fill('#in-parent2', 'Aa');
  for (const [genotype, message] of [
    ['A', 'Write for example AA or Aa'],
    ['ABab', 'next to each other: AaBb'],
    ['AO', 'IAi for AO'],
    ['Aa x Aa', 'Put the other parent in the other field'],
    ['AaBb', 'Both parents need the same genes'],
    ['A😀', '"😀" is not expected'],
  ]) {
    await page.fill('#in-parent1', genotype);
    await expect(result).toContainText(message, { timeout: 15000 });
    await expect(page.locator(picture)).toBeHidden();
  }
  await page.fill('#in-parent1', 'aa');
  await expect(result).toContainText('Phenotype ratio: 1:1');
  await expect(page.locator(picture)).toBeVisible();
  await page.fill('#in-traits', 'b=brown');
  await expect(result).toContainText('"b" is not an allele or genotype of this cross');
});

test('punnett-square: size limits', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  await page.fill('#in-parent2', 'AaBbCcDd');
  await page.fill('#in-parent1', 'AaBbCcDd');
  await expect(result).toContainText(/A_ B_ C_ D_\s+81 of 256\s+31.640625%/, { timeout: 15000 });
  await page.fill('#in-parent1', 'AaBbCcDdEe');
  await expect(result).toContainText('more than 4 genes');
  await fillLarge(page, '#in-parent1', 'AaBbCcDd'.padEnd(100));
  await expect(result).toContainText('81 of 256');
  await fillLarge(page, '#in-parent1', 'AaBbCcDd'.padEnd(101));
  await expect(result).toContainText('longer than 100 characters');
});
