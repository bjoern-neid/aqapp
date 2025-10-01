import { test, expect } from '@playwright/test';
import * as constants from './constants.js';

test('add ESP', async ({ page }) => {
    await page.addInitScript(({ constants }) => {
        localStorage.setItem(constants.STORAGE_KEY_AQUARIUMS, constants.SINGLE_UNMAPPED_AQUARIUM);
    }, { constants: constants });

    await page.goto('http://127.0.0.1:8080/devices');

    // Create ESP
    await page.getByTestId('button-esp-add').click();
    await page.getByTestId('input-esp-ip').click();
    await page.getByTestId('input-esp-ip').fill('192.168.1.174');
    await page.getByTestId('button-esp-check-availability').click();
    await expect(page.getByTestId('esp-status-message')).toBeVisible();
    await page.getByTestId('input-esp-name').click();
    await page.getByTestId('input-esp-name').fill('MyNewESP');
    await page.getByTestId('select-aquarium').selectOption('3ce965ce-16a1-498a-8ab1-930b114b2fb1');
    await page.getByTestId('button-esp-save').click();
    await page.goto('http://127.0.0.1:8080/devices');
    await expect(page.getByTestId('table-esps')).toContainText('192.168.1.174');

    // Assert ESP contains expected values
    await page.getByTestId('button-esp-edit').click();
    await expect(page.getByTestId('input-esp-ip')).toHaveValue('192.168.1.174');
    await expect(page.getByTestId('input-esp-name')).toHaveValue('MyNewESP');
    await page.goto('http://127.0.0.1:8080/devices');

    // Assert delete ESP works
    await page.getByTestId('button-esp-delete').click();
    await page.getByTestId('button-confirm-dialog-yes').click();
    await expect(page.getByTestId('table-esps')).not.toContainText('192.168.1.174');
});