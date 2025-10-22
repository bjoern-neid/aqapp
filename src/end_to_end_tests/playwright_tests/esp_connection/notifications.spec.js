import { test, expect } from '@playwright/test';
import * as constants from '../constants.js';
import { setupEsp } from './setup.ts';
import { TELEGRAM_TEST_BOT_TOKEN, TELEGRAM_TEST_CHAT_ID } from '../local_constants.js';

test.beforeEach('Setup ESP for tests', async ({ page }) => {
    await setupEsp(page);
});

test('sync notification targets configuration between app and ESP', async ({ page }) => {
    await page.goto('http://127.0.0.1:8080/notification-targets/9c178039-1103-4e7e-a614-d35e2f1ceff4');

    // Upload empty notification targets config to ESP
    await page.getByTestId('button-notification-targets-upload-to-esp').click();
    await page.getByTestId('button-confirm-dialog-yes').click();
    await expect(page.getByTestId('message-success')).toBeVisible();

    // Add a notification target to the configuration in the app
    await page.getByTestId('button-add-telegram-target').click();
    await page.getByTestId('input-telegram-target-id').click();
    await page.getByTestId('input-telegram-target-id').fill('1');
    await page.getByTestId('input-telegram-target-bot-token').click();
    await page.getByTestId('input-telegram-target-bot-token').fill(TELEGRAM_TEST_BOT_TOKEN);
    await page.getByTestId('input-telegram-target-chat-id').click();
    await page.getByTestId('input-telegram-target-chat-id').fill(TELEGRAM_TEST_CHAT_ID);
    await page.getByTestId('button-telegram-target-save').click();
    await expect(page.getByTestId('table-telegram-targets')).toContainText('1')

    // Assert configuration in app is replaced by config on ESP after loading from ESP
    await page.getByTestId('button-notification-targets-load-from-esp').click();
    await page.getByTestId('button-confirm-dialog-yes').click();
    await expect(page.getByTestId('table-telegram-targets')).not.toContainText('1')
});