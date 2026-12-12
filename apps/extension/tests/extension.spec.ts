import { test as base, expect, chromium, type BrowserContext, type Page } from '@playwright/test';
import path from 'node:path';

const dist = path.resolve(import.meta.dirname, '../dist');

const PAGE = `<!doctype html><html><body style="font:16px/1.5 Arial;padding:40px">
  <textarea id="ta" rows="6" cols="60"></textarea>
  <div id="ce" contenteditable="true" style="border:1px solid #ccc;min-height:80px;margin-top:20px;width:500px"></div>
  <input id="in" type="text" style="width:500px;font:16px Arial;padding:6px">
  <input id="em" type="email">
  <input id="pw" type="password">
  <textarea id="code" spellcheck="false"></textarea>
  <iframe id="fr" style="width:520px;height:120px" srcdoc="<div id='ce2' contenteditable='true' style='font:16px Arial;min-height:60px'></div>"></iframe>
  <div id="sh"></div>
  <script>
    const r = document.getElementById('sh').attachShadow({ mode: 'open' });
    r.innerHTML = '<textarea id="sta" rows="3" cols="60"></textarea>';
  </script>
</body></html>`;

const test = base.extend<{ context: BrowserContext }>({
  // eslint-disable-next-line no-empty-pattern
  context: async ({}, use) => {
    const context = await chromium.launchPersistentContext('', {
      channel: 'chromium',
      executablePath: process.env.PW_CHROMIUM_PATH || undefined,
      args: [`--disable-extensions-except=${dist}`, `--load-extension=${dist}`],
    });
    await context.route('https://writiq.test/**', (route) => route.fulfill({ contentType: 'text/html', body: PAGE }));
    await use(context);
    await context.close();
  },
});

const overlay = (page: Page) => page.locator('writiq-overlay').last();
const MISTAKES = 'i has went to teh store and recieve two apple.';

test('underlines mistakes in a textarea and applies a fix', async ({ context }) => {
  const page = await context.newPage();
  await page.goto('https://writiq.test/');
  await page.locator('#ta').click();
  await page.keyboard.type('Thank you for you’re quick reply. I recieved the letter.');
  await expect(overlay(page).locator('.u').first()).toBeVisible({ timeout: 30_000 });
  await expect(overlay(page).locator('.badge')).toHaveText(/\d/);
  await overlay(page).locator('.badge').click();
  const card = overlay(page).locator('.card');
  await expect(card).toBeVisible();
  await card.locator('.rep').first().click();
  await expect(page.locator('#ta')).toHaveValue(/Thank you for your quick reply/);
});

test('works in a rich-text editor', async ({ context }) => {
  const page = await context.newPage();
  await page.goto('https://writiq.test/');
  await page.locator('#ce').click();
  await page.keyboard.type('I am knowing the answer. It was to late.');
  await expect(overlay(page).locator('.u').first()).toBeVisible({ timeout: 30_000 });
  await overlay(page).locator('.badge').click();
  await overlay(page).locator('.card .rep').first().click();
  await expect(page.locator('#ce')).toContainText('I know the answer');
});

test('checks single-line text inputs', async ({ context }) => {
  const page = await context.newPage();
  await page.goto('https://writiq.test/');
  await page.locator('#in').click();
  await page.keyboard.type(MISTAKES);
  await expect(overlay(page).locator('.u').first()).toBeVisible({ timeout: 30_000 });
  await overlay(page).locator('.badge').click();
  await overlay(page).locator('.card .rep').first().click();
  await expect(page.locator('#in')).toHaveValue(/^I has went/);
});

test('checks editors inside iframes and shadow DOM', async ({ context }) => {
  const page = await context.newPage();
  await page.goto('https://writiq.test/');
  const frame = page.frameLocator('#fr');
  await frame.locator('#ce2').click();
  await page.keyboard.type(MISTAKES);
  await expect(frame.locator('writiq-overlay .u').first()).toBeVisible({ timeout: 30_000 });

  await page.locator('#sh textarea').click(); // Playwright pierces open shadow roots
  await page.keyboard.type(MISTAKES);
  await expect(page.locator('body > writiq-overlay, html > writiq-overlay').locator('.u').first()).toBeVisible({ timeout: 30_000 });
});

test('predicts the word being typed; Tab accepts, Esc dismisses', async ({ context }) => {
  const page = await context.newPage();
  await page.goto('https://writiq.test/');
  await page.locator('#ta').click();
  await page.keyboard.type('Thank you for your qu');
  const ghost = overlay(page).locator('.ghost');
  await expect(ghost).toBeVisible({ timeout: 30_000 });
  await page.keyboard.press('Tab');
  await expect(page.locator('#ta')).toHaveValue(/Thank you for your qu\w{3,}$/);
  await page.keyboard.type(' and your pat');
  await expect(ghost).toBeVisible();
  await page.keyboard.press('Escape');
  await expect(ghost).toHaveCount(0);
  await expect(page.locator('#ta')).toHaveValue(/your pat$/);
});

test('never reads password, email or spellcheck-off fields', async ({ context }) => {
  const page = await context.newPage();
  await page.goto('https://writiq.test/');
  await page.locator('#code').click();
  await page.keyboard.type('fn recieve(teh: u8) {}');
  await page.waitForTimeout(2500);
  await expect(overlay(page).locator('.u')).toHaveCount(0);
  for (const id of ['#pw', '#em']) {
    await page.locator(id).click();
    await page.keyboard.type('recieved teh');
    await page.waitForTimeout(1000);
    await expect(overlay(page).locator('.badge')).toHaveCount(0);
  }
});
