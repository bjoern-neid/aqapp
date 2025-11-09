import { test, expect } from '@playwright/test';
import { setupEsp } from './setup.ts';

test.beforeEach('Setup ESP for tests', async ({ page }) => {
    await setupEsp(page);
});

test('run action on ESP', async ({ page }) => {
    await page.goto('http://127.0.0.1:8080/actions');
    await page.getByTestId('select-esp').selectOption('9c178039-1103-4e7e-a614-d35e2f1ceff4');

    // Create action
    await page.getByTestId('select-action-type').selectOption('NotifyAction');
    await page.getByTestId('input-notify-action-message').click();
    await page.getByTestId('input-notify-action-message').fill('TestMessage');
    await page.getByTestId('select-severity-level').selectOption('Warning');
    await page.getByTestId('input-notify-action-source').click();
    await page.getByTestId('input-notify-action-source').fill('Test');
    await page.getByTestId('checkbox-notification-target-0').check();
    await page.getByTestId('button-action-run').click();

    // Assert action is successfully run by ESP
    await expect(page.getByTestId('message-success')).toBeVisible();
});