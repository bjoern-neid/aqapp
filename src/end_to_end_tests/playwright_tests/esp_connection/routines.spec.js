import { test, expect } from '@playwright/test';
import * as constants from '../constants.js';
import { setupEsp } from './setup.ts';

test.beforeEach('Setup ESP for tests', async ({ page }) => {
    await setupEsp(page);
});

test('sync routines configuration between app and ESP', async ({ page }) => {
    await page.goto('http://127.0.0.1:8080/routines/9c178039-1103-4e7e-a614-d35e2f1ceff4');

    // Upload empty routines config to ESP
    await page.getByTestId('button-routines-upload-to-esp').click();
    await page.getByTestId('button-confirm-dialog-yes').click();
    await expect(page.getByTestId('message-success')).toBeVisible();
    // Add a routine to the configuration in the app
    await page.getByTestId('button-add-routine').click();
    await page.getByTestId('input-routine-name').click();
    await page.getByTestId('input-routine-name').fill('Routine1');
    await page.getByTestId('button-add-sequential-action').click();
    await page.getByTestId('select-action-type').selectOption('NotifyAction');
    await page.getByTestId('input-notify-action-message').click();
    await page.getByTestId('input-notify-action-message').fill('Test');
    await page.getByTestId('input-notify-action-source').click();
    await page.getByTestId('input-notify-action-source').fill('Test');
    await page.getByTestId('button-routine-submit-action').click();
    await page.getByTestId('button-save-routine').click();
    await expect(page.getByTestId('table-routines')).toContainText('Routine1');

    // Assert configuration in app is replaced by config on ESP after loading from ESP
    await page.getByTestId('button-routines-load-from-esp').click();
    await page.getByTestId('button-confirm-dialog-yes').click();
    await expect(page.getByTestId('table-routines')).not.toContainText('Routine1');
});