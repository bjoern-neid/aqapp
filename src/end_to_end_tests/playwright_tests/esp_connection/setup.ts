import { expect, Page } from '@playwright/test';
import * as constants from '../constants.js';
import { ESP_IP } from '../local_constants.js';

/**
 * Configures an ESP with the IP address provided by `ESP_IP` and asserts the ESP is reachable.
 * This method shall be called at the beginning of each test requiring the availability of an ESP.
 * @param page The page object used by the calling test
 */
export async function setupEsp(page: Page) {
    await page.addInitScript(({ constants }) => {
        localStorage.setItem(constants.STORAGE_KEY_ESPS, constants.SINGLE_ESP);
    }, { constants: constants });

    await page.goto('http://127.0.0.1:8080/devices/edit/9c178039-1103-4e7e-a614-d35e2f1ceff4');

    await page.getByTestId('input-esp-ip').click();
    await page.getByTestId('input-esp-ip').fill(ESP_IP);
    await page.getByTestId('button-esp-check-availability').click();
    // ESP must be available on the network in order to run the test case after setup
    await expect(page.getByTestId('esp-status-message')).toContainText('Available');
    await page.getByTestId('button-esp-save').click();
}

/**
 * Configures an ESP with the IP address provided by `ESP_IP` and asserts the ESP is reachable.
 * This method shall be called at the beginning of each test requiring the availability of an ESP.
 * @param page The page object used by the calling test
 */
export async function setupEsp(page: Page) {
    await page.addInitScript(({ constants }) => {
        localStorage.setItem(constants.STORAGE_KEY_ESPS, constants.SINGLE_ESP);
    }, { constants: constants });

    await page.goto('http://127.0.0.1:8080/devices/edit/9c178039-1103-4e7e-a614-d35e2f1ceff4');

    await page.getByTestId('input-esp-ip').click();
    await page.getByTestId('input-esp-ip').fill(ESP_IP);
    await page.getByTestId('button-esp-check-availability').click();
    // ESP must be available on the network in order to run the test case after setup
    await expect(page.getByTestId('esp-status-message')).toContainText('Available');
    await page.getByTestId('button-esp-save').click();
}