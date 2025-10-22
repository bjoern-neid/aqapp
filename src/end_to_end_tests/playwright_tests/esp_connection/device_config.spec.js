import { test, expect } from '@playwright/test';
import * as constants from '../constants.js';
import { setupEsp } from './setup.ts';

test.beforeEach('Setup ESP for tests', async ({ page }) => {
    await setupEsp(page);
});

test('sync device configuration between app and ESP', async ({ page }) => {
    await page.goto('http://127.0.0.1:8080/device-config/9c178039-1103-4e7e-a614-d35e2f1ceff4');
    // Upload empty device config to ESP
    await page.getByTestId('button-edit-device-upload-config-to-esp').click();
    await page.getByTestId('button-confirm-dialog-yes').click();
    await expect(page.getByTestId('message-success')).toBeVisible();
    // Add a simple pump to device configuration in app
    await page.getByTestId('button-add-simple-pump').click();
    await page.getByTestId('input-device-name').click();
    await page.getByTestId('input-device-name').fill('Pump1');
    await page.getByTestId('select-device-pin-num').selectOption('21');
    await page.getByTestId('input-simple-pump-throughput').click();
    await page.getByTestId('input-simple-pump-throughput').fill('20');
    await page.getByTestId('button-save-simple-pump').click();
    await expect(page.getByTestId('table-simple-pumps')).toContainText('Pump1');

    // Assert configuration in app is replaced by config on ESP after loading from ESP
    await page.getByTestId('button-edit-device-load-config-from-esp').click();
    await page.getByTestId('button-confirm-dialog-yes').click();
    await expect(page.getByTestId('table-simple-pumps')).not.toContainText('Pump1');
});