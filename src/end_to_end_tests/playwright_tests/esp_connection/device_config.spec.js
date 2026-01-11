import { test, expect, Page } from '@playwright/test';
import * as constants from '../constants.js';
import { setupEsp } from './setup.ts';

const LOCAL_SIMPLE_PUMP_NAME = 'Pump1';

test.beforeEach('Setup ESP for tests', async ({ page }) => {
    await setupEsp(page);
});

test('sync device configuration between app and ESP', async ({ page }) => {
    await goToDeviceConfigView(page);

    // Upload empty device config to ESP
    await uploadConfigToEsp(page);
    await expect(page.getByTestId('message-success')).toBeVisible();

    // Add a simple pump to device configuration in app
    await addSimplePumpInApp(page);
    await expect(page.getByTestId('table-simple-pumps')).toContainText(LOCAL_SIMPLE_PUMP_NAME);

    // Assert configuration in app is replaced by config on ESP after loading from ESP
    await loadConfigFromEsp(page);
    await expect(page.getByTestId('table-simple-pumps')).not.toContainText(LOCAL_SIMPLE_PUMP_NAME);
});

async function goToDeviceConfigView(page) {
    await page.getByTestId('button-navbar-toggle-expand-menu').click();
    await page.getByTestId('button-expand-menu-device-config').click();
    await page.getByTestId('select-esp').selectOption('9c178039-1103-4e7e-a614-d35e2f1ceff4');
}

async function uploadConfigToEsp(page) {
    await page.getByTestId('button-edit-device-upload-config-to-esp').click();
    await page.getByTestId('button-confirm-dialog-yes').click();
}

async function addSimplePumpInApp(page) {
    await page.getByTestId('button-add-simple-pump').click();
    await page.getByTestId('input-device-name').click();
    await page.getByTestId('input-device-name').fill(LOCAL_SIMPLE_PUMP_NAME);
    await page.getByTestId('select-device-pin-num').selectOption('21');
    await page.getByTestId('input-simple-pump-throughput').click();
    await page.getByTestId('input-simple-pump-throughput').fill('20');
    await page.getByTestId('button-save-simple-pump').click();
}

async function loadConfigFromEsp(page) {
    await page.getByTestId('button-edit-device-load-config-from-esp').click();
    await page.getByTestId('button-confirm-dialog-yes').click();
}

test('device configuration compare', async ({ page }) => {
    await goToDeviceConfigView(page);

    // Upload empty device config to ESP
    await uploadConfigToEsp(page);
    // Add a simple pump to device configuration in app
    await addSimplePumpInApp(page);

    // Go to configuration compare view
    await page.getByTestId('button-navbar-toggle-expand-menu').click();
    await page.getByTestId('button-expand-menu-config-compare').click();
    await page.getByTestId('select-esp').selectOption('9c178039-1103-4e7e-a614-d35e2f1ceff4');
    await page.getByTestId('select-configuration-type').selectOption('Devices');

    // Assert config diff contains empty simple pumps from ESP as well as simple pump present in app
    await expect(page.getByTestId('text-config-compare-diff')).toContainText('"simple_pumps": []');
    await expect(page.getByTestId('text-config-compare-diff')).toContainText(LOCAL_SIMPLE_PUMP_NAME);

    // Assert go to config view navigates to correct config type and ESP
    await page.getByTestId('button-config-compare-go-to-config-view').click();
    await expect(page).toHaveURL('http://127.0.0.1:8080/device-config/9c178039-1103-4e7e-a614-d35e2f1ceff4')
});