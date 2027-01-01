import { test, expect, type Page } from '@playwright/test';

async function startWithSample(page: Page, query = '') {
  await page.goto(`./${query}`);
  await page.getByRole('button', { name: /sample letter/i }).click();
  await expect(page.locator('.wq-issue').first()).toBeVisible({ timeout: 30_000 });
}

test('checks the sample letter on the device and explains suggestions', async ({ page }) => {
  const errors: string[] = [];
  page.on('pageerror', (e) => errors.push(e.message));
  await startWithSample(page);
  const flagged = await page.locator('.wq-issue').allTextContents();
  for (const expected of ['am having', 'am knowing', 'recieved', 'preponed', '12 lakh', "you're"]) {
    expect(flagged.some((t) => t.includes(expected)), `expected “${expected}” to be flagged`).toBe(true);
  }
  // Names and Hinglish are respected.
  expect(flagged.some((t) => t.includes('Rohan'))).toBe(false);
  expect(flagged.some((t) => t.includes('hain'))).toBe(false);
  await expect(page.getByText(/Checked locally in \d+ ms/)).toBeVisible();
  expect(errors).toEqual([]);
});

test('applies one suggestion, then fixes all mistakes in one step', async ({ page }) => {
  await startWithSample(page);
  await page.locator('.wq-issue', { hasText: 'recieved' }).click();
  await page.getByRole('button', { name: 'received', exact: true }).click();
  await expect(page.locator('.cm-content')).toContainText('I received the offer');
  await page.getByRole('button', { name: /Fix \d+ mistakes?/ }).click();
  await expect(page.locator('.cm-content')).toContainText('I have five years');
  await expect(page.locator('.cm-content')).toContainText('I know Python');
  await page.keyboard.press('Control+z');
  await expect(page.locator('.cm-content')).toContainText('I am having five years');
});

test('global audience is a choice, not an error', async ({ page }) => {
  await startWithSample(page);
  await page.getByRole('button', { name: 'Local', exact: true }).click();
  await page.getByLabel('Your English').selectOption('en-IN');
  await expect(page.locator('.wq-issue', { hasText: 'preponed' })).toHaveCount(0);
  await page.getByRole('button', { name: /Global/ }).click();
  await expect(page.locator('.wq-issue', { hasText: 'preponed' })).toHaveCount(1);
});

test('rewrite review shows the meaning guard and applies only kept changes', async ({ page }) => {
  await startWithSample(page, '?test-ai');
  await page.getByRole('button', { name: 'Improve' }).click();
  await expect(page.getByText('Check these before you accept')).toBeVisible();
  await expect(page.getByText('Number dropped:')).toBeVisible();
  await page.getByRole('button', { name: /Apply/ }).first().click();
  await expect(page.locator('.cm-content')).toContainText('1.2 million');
});

test('quick panel checks pasted text', async ({ page }) => {
  await page.goto('./quick.html');
  await page.locator('.cm-content').click();
  await page.keyboard.insertText('Me and him are agree that I am knowing the answer.');
  await expect(page.locator('.wq-issue').first()).toBeVisible({ timeout: 30_000 });
  await expect(page.locator('.note').first()).toBeVisible();
});

test('works on a phone-sized screen', async ({ page }) => {
  await page.setViewportSize({ width: 390, height: 844 });
  await startWithSample(page);
  await expect(page.getByRole('toolbar', { name: 'Rewrite' })).toBeVisible();
});

test('Windows shows the installed version and checks for updates automatically or on request', async ({ page }) => {
  const feed = 'https://api.github.com/repos/LeoSantiano/LS_Grammer/releases/latest';
  let checks = 0;
  await page.addInitScript(() => {
    Object.defineProperty(window, '__TAURI_INTERNALS__', {
      value: {
        invoke: async (command: string) => {
          if (command === 'plugin:app|version') return '0.8.0';
          if (command === 'ai_status') return { supported: false, models: [], active: null };
        },
      },
    });
  });
  await page.route(feed, (route) => {
    checks++;
    return route.fulfill({ json: {
      tag_name: 'v0.8.1', draft: false, prerelease: false,
      assets: [{ name: 'Writiq_0.8.1_x64-setup.exe', state: 'uploaded' }],
    } });
  });

  await startWithSample(page);
  await expect(page.getByText('Writiq 0.8.1 is available.')).toBeVisible();
  await page.getByRole('button', { name: 'Settings', exact: true }).click();
  await expect(page.getByText(/^Writiq 0\.8\.0\./)).toBeVisible();
  await page.getByRole('checkbox', { name: 'Check GitHub for updates at startup' }).uncheck();
  await page.reload();
  await expect(page.locator('.wq-issue').first()).toBeVisible({ timeout: 30_000 });
  expect(checks).toBe(1);

  await page.getByRole('button', { name: 'Settings', exact: true }).click();
  await page.getByRole('button', { name: 'Check for updates' }).click();
  await expect(page.getByRole('link', { name: 'Download Writiq 0.8.1' })).toHaveAttribute(
    'href', 'https://github.com/LeoSantiano/LS_Grammer/releases/tag/v0.8.1',
  );
  expect(checks).toBe(2);
});
