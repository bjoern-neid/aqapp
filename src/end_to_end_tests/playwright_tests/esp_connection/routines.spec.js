import { test, expect } from '@playwright/test';
import * as constants from '../constants.js';
import { setupEsp } from './setup.ts';

const LOCAL_ROUTINE_NAME = 'Routine1';

test.beforeEach('Setup ESP for tests', async ({ page }) => {
    await setupEsp(page);
});

test('sync routines configuration between app and ESP', async ({ page }) => {
    await goToRoutinesView(page);

    // Upload empty routines config to ESP
    await uploadConfigToEsp(page);
    await expect(page.getByTestId('message-success')).toBeVisible();

    // Add a routine to the configuration in the app
    await addRoutineInApp(page);
    await expect(page.getByTestId('table-routines')).toContainText(LOCAL_ROUTINE_NAME);

    // Assert configuration in app is replaced by config on ESP after loading from ESP
    await loadConfigFromEsp(page);
    await expect(page.getByTestId('table-routines')).not.toContainText(LOCAL_ROUTINE_NAME);
});

async function goToRoutinesView(page) {
    await page.getByTestId('button-navbar-toggle-expand-menu').click();
    await page.getByTestId('button-expand-menu-esps').click();
    await page.getByTestId('button-esp-routines').click();
}

async function uploadConfigToEsp(page) {
    await page.getByTestId('button-routines-upload-to-esp').click();
    await page.getByTestId('button-confirm-dialog-yes').click();
}

async function addRoutineInApp(page) {
    await page.getByTestId('button-add-routine').click();
    await page.getByTestId('input-routine-name').click();
    await page.getByTestId('input-routine-name').fill(LOCAL_ROUTINE_NAME);
    await page.getByTestId('button-add-sequential-action').click();
    await page.getByTestId('select-action-type').selectOption('NotifyAction');
    await page.getByTestId('input-notify-action-message').click();
    await page.getByTestId('input-notify-action-message').fill('Test');
    await page.getByTestId('input-notify-action-source').click();
    await page.getByTestId('input-notify-action-source').fill('Test');
    await page.getByTestId('button-routine-submit-action').click();
    await page.getByTestId('button-save-routine').click();
}

async function loadConfigFromEsp(page) {
    await page.getByTestId('button-routines-load-from-esp').click();
    await page.getByTestId('button-confirm-dialog-yes').click();
}

test('routines configuration compare', async ({ page }) => {
    await goToRoutinesView(page);
    // Upload empty routines config to ESP
    await uploadConfigToEsp(page);
    // Add a routine to the configuration in the app
    await addRoutineInApp(page);

    // Go to configuration compare view
    await page.getByTestId('button-navbar-toggle-expand-menu').click();
    await page.getByTestId('button-expand-menu-config-compare').click();
    await page.getByTestId('select-esp').selectOption('9c178039-1103-4e7e-a614-d35e2f1ceff4');
    await page.getByTestId('select-configuration-type').selectOption('Routines');

    // Assert config diff contains empty routines from ESP as well as routine present in app
    await expect(page.getByTestId('text-config-compare-diff')).toContainText('[]');
    await expect(page.getByTestId('text-config-compare-diff')).toContainText(`"name": "${LOCAL_ROUTINE_NAME}"`);

    // Assert go to config view navigates to correct config type and ESP
    await page.getByTestId('button-config-compare-go-to-config-view').click();
    await expect(page).toHaveURL('http://127.0.0.1:8080/routines/9c178039-1103-4e7e-a614-d35e2f1ceff4')
});