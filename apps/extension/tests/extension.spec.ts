import { test as base, expect, chromium, type BrowserContext } from '@playwright/test';
import path from 'node:path';

const dist = path.resolve(import.meta.dirname, '../dist');

const test = base.extend<{ context: BrowserContext }>({
  // eslint-disable-next-line no-empty-pattern
  context: async ({}, use) => {
    const context = await chromium.launchPersistentContext('', {
      channel: 'chromium',
      executablePath: process.env.PW_CHROMIUM_PATH || undefined,
      args: [`--disable-extensions-except=${dist}`, `--load-extension=${dist}`],
    });
    await context.route('https://writiq.test/**', (route) =>
      route.fulfill({
        contentType: 'text/html',
        body: `<!doctype html><html><body style="font:16px/1.5 Arial;padding:40px">
          <textarea id="ta" rows="6" cols="60"></textarea>
          <div id="ce" contenteditable="true" style="border:1px solid #ccc;min-height:80px;margin-top:20px;width:500px"></div>
          <input id="pw" type="password">
          <textarea id="code" spellcheck="false"></textarea>
        </body></html>`,
      }),
    );
    await use(context);
    await context.close();
  },
});

const overlay = (page: import('@playwright/test').Page) => page.locator('writiq-overlay');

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

test('never reads password fields or fields that turned spellcheck off', async ({ context }) => {
  const page = await context.newPage();
  await page.goto('https://writiq.test/');
  await page.locator('#code').click();
  await page.keyboard.type('fn recieve(teh: u8) {}');
  await page.waitForTimeout(2500);
  await expect(overlay(page).locator('.u')).toHaveCount(0);
  await page.locator('#pw').click();
  await page.keyboard.type('recieved');
  await page.waitForTimeout(1000);
  await expect(overlay(page).locator('.badge')).toHaveCount(0);
});
