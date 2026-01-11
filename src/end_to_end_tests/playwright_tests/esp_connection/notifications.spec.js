import { test, expect } from '@playwright/test';
import * as constants from '../constants.js';
import { setupEsp } from './setup.ts';
import { TELEGRAM_TEST_BOT_TOKEN, TELEGRAM_TEST_CHAT_ID } from '../local_constants.js';

const LOCAL_TELEGRAM_TARGET_ID = '1';

test.beforeEach('Setup ESP for tests', async ({ page }) => {
    await setupEsp(page);
});

test('sync notification targets configuration between app and ESP', async ({ page }) => {
    await goToNotificationTargetsView(page);

    // Upload empty notification targets config to ESP
    await uploadConfigToEsp(page);
    await expect(page.getByTestId('message-success')).toBeVisible();

    // Add a notification target to the configuration in the app
    await addTelegramTargetInApp(page);
    await expect(page.getByTestId('table-telegram-targets')).toContainText(LOCAL_TELEGRAM_TARGET_ID)

    // Assert configuration in app is replaced by config on ESP after loading from ESP
    await loadConfigFromEsp(page);
    await expect(page.getByTestId('table-telegram-targets')).not.toContainText(LOCAL_TELEGRAM_TARGET_ID)
});

async function goToNotificationTargetsView(page) {
    await page.getByTestId('button-navbar-toggle-expand-menu').click();
    await page.getByTestId('button-expand-menu-esps').click();
    await page.getByTestId('button-esp-notification-targets').click();
}

async function uploadConfigToEsp(page) {
    await page.getByTestId('button-notification-targets-upload-to-esp').click();
    await page.getByTestId('button-confirm-dialog-yes').click();
}

async function addTelegramTargetInApp(page) {
    await page.getByTestId('button-add-telegram-target').click();
    await page.getByTestId('input-telegram-target-id').click();
    await page.getByTestId('input-telegram-target-id').fill(LOCAL_TELEGRAM_TARGET_ID);
    await page.getByTestId('input-telegram-target-bot-token').click();
    await page.getByTestId('input-telegram-target-bot-token').fill(TELEGRAM_TEST_BOT_TOKEN);
    await page.getByTestId('input-telegram-target-chat-id').click();
    await page.getByTestId('input-telegram-target-chat-id').fill(TELEGRAM_TEST_CHAT_ID);
    await page.getByTestId('button-telegram-target-save').click();
}

async function loadConfigFromEsp(page) {
    await page.getByTestId('button-notification-targets-load-from-esp').click();
    await page.getByTestId('button-confirm-dialog-yes').click();
}

test('notification target configuration compare', async ({ page }) => {
    await goToNotificationTargetsView(page);
    // Upload empty notification targets config to ESP
    await uploadConfigToEsp(page);
    // Add a notification target to the configuration in the app
    await addTelegramTargetInApp(page);
    // Waiting is necessary as validation of Telegram target takes some time. Otherwise the config compare view is opened before validation is finished leading to the Telegram target not being saved.
    await expect(page.getByTestId('table-telegram-targets')).toContainText(LOCAL_TELEGRAM_TARGET_ID)

    // Go to configuration compare view
    await page.getByTestId('button-navbar-toggle-expand-menu').click();
    await page.getByTestId('button-expand-menu-config-compare').click();
    await page.getByTestId('select-esp').selectOption('9c178039-1103-4e7e-a614-d35e2f1ceff4');
    await page.getByTestId('select-configuration-type').selectOption('NotificationTargets');

    // Assert config diff contains empty telegram targets from ESP as well as telegram target present in app
    await expect(page.getByTestId('text-config-compare-diff')).toContainText('"telegram_targets": []');
    await expect(page.getByTestId('text-config-compare-diff')).toContainText(`"telegram_targets": [ { "id": ${LOCAL_TELEGRAM_TARGET_ID}`);

    // Assert go to config view navigates to correct config type and ESP
    await page.getByTestId('button-config-compare-go-to-config-view').click();
    await expect(page).toHaveURL('http://127.0.0.1:8080/notification-targets/9c178039-1103-4e7e-a614-d35e2f1ceff4')
});