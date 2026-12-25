import { test, expect, fillLarge } from './fixtures';

const url = '/tools/note-frequency-converter/';
const out = '#tool-output';
const wait = { timeout: 15000 };

// 261.6256 Hz and MIDI 60: Wikipedia, "Scientific pitch notation", table of note frequencies.
test('note-frequency-converter: exact result', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  await expect(result).toHaveText('');
  await page.fill('#in-input', 'C4');
  await expect(result).toContainText('261.6256', wait);
  expect(await result.textContent()).toBe(
    ['C4 is 261.6256 Hz', '', 'MIDI note number: 60', 'Tuning: A4 = 440 Hz and middle C = C4'].join('\n'),
  );
  await expect(page.getByRole('link', { name: 'Download' })).toBeVisible();
});

// 442 Hz is 7.85 cents above 440 Hz; the note names go through every option.
test('note-frequency-converter: deep link and every option', async ({ page }) => {
  await page.goto(`${url}?${new URLSearchParams({ input: '442, MIDI 61', a4: '440', middle_c: 'C3', spelling: 'flats' })}`);
  const result = page.locator(out);
  await expect(result).toContainText(/442 Hz +442\.0000 +A3 +\+7\.85 +69/, wait);
  await expect(result).toContainText(/MIDI 61 +277\.1826 +Db3 \/ C#3 +0 +61/);
  await page.selectOption('#in-middle_c', 'C5');
  await expect(result).toContainText('Db5 / C#5');
  await page.selectOption('#in-middle_c', 'C4');
  await page.selectOption('#in-spelling', 'sharps');
  await expect(result).toContainText('C#4 / Db4');
  await page.fill('#in-a4', '442');
  await expect(result).toContainText(/442 Hz +442\.0000 +A4 +0 +69/);
  // tonal 6.20.1: Midi.midiToFreq(61, 442)
  await expect(result).toContainText('278.4426');
  await page.fill('#in-a4', '');
  await expect(result).toContainText('A4 = 440 Hz');
  for (const a4 of ['299.9', '600.1', '-440']) {
    await page.fill('#in-a4', a4);
    await expect(result).toContainText('The A4 tuning must be from 300 to 600 Hz');
    await expect(result).toHaveClass(/error/);
  }
});

test('note-frequency-converter: forms of a note and octaves at C', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  for (const [input, text] of [
    ['Cb4', 'Cb4 / B3 is 246.9417 Hz'],
    ['B#3', 'B#3 / C4 is 261.6256 Hz'],
    ['E♯4', 'E#4 / F4 is 349.2282 Hz'],
    ['C♯4/D♭4', 'C#4 / Db4 is 277.1826 Hz'],
    ['C-1', 'C-1 is 8.1758 Hz'],
    ['A4 +20 cents', '445.1126 Hz, nearest to A4, 20.00 cents sharp'],
    ['432', '432 Hz is nearest to A4, 31.77 cents flat'],
    ['0.44 kHz', '440 Hz is A4, in tune'],
  ]) {
    await page.fill('#in-input', input);
    await expect(result).toContainText(text, wait);
    await expect(result).not.toHaveClass(/error/);
  }
});

test('note-frequency-converter: two readings are refused or named', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  for (const [input, message] of [
    ['1,500', 'can be read in more than one way'],
    ['1 500', 'could be 1500 or 2 entries'],
    ['A', 'has no octave'],
    ['A4=432', 'put the frequency of A in the A4 tuning field'],
    ['A4 +20', 'a number without a unit'],
    ['C4-E4', 'Ranges are not supported'],
    ['H4', 'write B for H'],
    ['MIDI 128', 'from 0 to 127'],
    ['0 Hz', 'outside the range of 1 to 100000 Hz'],
  ]) {
    await page.fill('#in-input', input);
    await expect(result).toContainText(message, wait);
    await expect(result).toHaveClass(/error/);
  }
  await page.fill('#in-input', '60');
  await expect(result).toContainText('60 was read as Hz. For the MIDI note number, write "MIDI 60" (C4, 261.6256 Hz).');
  await page.fill('#in-input', 'A4 432');
  await expect(result).toContainText('was read as two entries');
});

test('note-frequency-converter: examples and limits', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  // Published guitar tuning: 82.41, 110, 146.83, 196, 246.94, 329.63 Hz.
  await page.getByRole('button', { name: 'Guitar strings' }).click();
  for (const hz of ['82.4069', '110.0000', '146.8324', '195.9977', '246.9417', '329.6276']) {
    await expect(result).toContainText(hz, wait);
  }
  await page.getByRole('button', { name: 'One octave at A4 = 432 Hz' }).click();
  await expect(result).toContainText('13 entries converted with A4 = 432 Hz');
  await expect(page.locator('.notes-table')).toContainText('256.8687');
  await fillLarge(page, '#in-input', 'A4\n'.repeat(500));
  await expect(result).toContainText('500 entries converted');
  await fillLarge(page, '#in-input', 'A4\n'.repeat(501));
  await expect(result).toContainText('at most 500');
  await fillLarge(page, '#in-input', 'A'.repeat(10001));
  await expect(result).toContainText('at most 10000 characters');
});
