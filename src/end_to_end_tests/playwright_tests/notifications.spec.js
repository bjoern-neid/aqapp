import { test, expect } from '@playwright/test';
import * as constants from './constants.js';
import * as local_constants from './local_constants.js';

// The tests require an internet connection on the test machine in order to access the Telegram API

test('edit telegram notification target', async ({ page }) => {
    await page.addInitScript(({ constants }) => {
        localStorage.setItem(constants.STORAGE_KEY_ESPS, constants.SINGLE_ESP);
    }, { constants: constants });

    await page.goto('http://127.0.0.1:8080/notification-targets/9c178039-1103-4e7e-a614-d35e2f1ceff4');

    // Assert serial target with id 0 is always present
    await expect(page.getByTestId('select-notification-target')).toHaveValue('0');

    // Create telegram target
    await page.getByTestId('button-add-telegram-target').click();
    await page.getByTestId('input-telegram-target-id').click();
    await page.getByTestId('input-telegram-target-id').fill('1');
    await page.getByTestId('input-telegram-target-bot-token').click();
    await page.getByTestId('input-telegram-target-bot-token').fill(local_constants.TELEGRAM_TEST_BOT_TOKEN);
    await page.getByTestId('input-telegram-target-chat-id').click();
    await page.getByTestId('input-telegram-target-chat-id').fill(local_constants.TELEGRAM_TEST_CHAT_ID);
    await page.getByRole('button', { name: 'Save' }).click();
    await expect(page.getByTestId('table-telegram-targets')).toContainText('1');

    // Assert telegram target has expected values
    await page.getByTestId('button-edit-telegram-target').click();
    await expect(page.getByTestId('input-telegram-target-id')).toHaveValue('1');
    await expect(page.getByTestId('input-telegram-target-bot-token')).toHaveValue(local_constants.TELEGRAM_TEST_BOT_TOKEN);
    await expect(page.getByTestId('input-telegram-target-chat-id')).toHaveValue(local_constants.TELEGRAM_TEST_CHAT_ID);
    await page.getByTestId('button-telegram-target-save').click();

    // Assert delete telegram target works
    await page.getByTestId('button-delete-telegram-target').click();
    await page.getByTestId('button-confirm-dialog-yes').click();
    await expect(page.getByTestId('table-telegram-targets')).not.toContainText('1');
});

test('telegram notification target validation', async ({ page }) => {
    await page.addInitScript(({ constants }) => {
        localStorage.setItem(constants.STORAGE_KEY_ESPS, constants.SINGLE_ESP);
    }, { constants: constants });

    await page.goto('http://127.0.0.1:8080/notification-targets/9c178039-1103-4e7e-a614-d35e2f1ceff4');
    await page.getByTestId('button-add-telegram-target').click();

    // Already existing notification target id
    await page.getByTestId('input-telegram-target-id').click();
    await page.getByTestId('input-telegram-target-id').fill('0');
    await page.getByTestId('input-telegram-target-bot-token').click();
    await page.getByTestId('input-telegram-target-bot-token').fill(local_constants.TELEGRAM_TEST_BOT_TOKEN);
    await page.getByTestId('input-telegram-target-chat-id').click();
    await page.getByTestId('input-telegram-target-chat-id').fill(local_constants.TELEGRAM_TEST_CHAT_ID);
    await page.getByTestId('button-telegram-target-save').click();
    await expect(page.getByTestId('message-error')).toBeVisible();

    // Invalid bot token
    await page.getByTestId('input-telegram-target-id').click();
    await page.getByTestId('input-telegram-target-id').fill('1');
    await page.getByTestId('input-telegram-target-bot-token').click();
    await page.getByTestId('input-telegram-target-bot-token').fill('invalid-bot-token');
    await page.getByTestId('button-telegram-target-save').click();
    await expect(page.getByTestId('message-error')).toBeVisible();

    // Invalid chat id
    await page.getByTestId('input-telegram-target-bot-token').click();
    await page.getByTestId('input-telegram-target-bot-token').fill(local_constants.TELEGRAM_TEST_BOT_TOKEN);
    await page.getByTestId('input-telegram-target-chat-id').click();
    await page.getByTestId('input-telegram-target-chat-id').fill('invalid-chat-id');
    await page.getByTestId('button-telegram-target-save').click();
    await expect(page.getByTestId('message-error')).toBeVisible();
});