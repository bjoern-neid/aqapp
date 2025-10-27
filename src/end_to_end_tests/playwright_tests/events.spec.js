import { test, expect } from '@playwright/test';
import * as constants from './constants.js';

test.beforeEach('Load ESP, devices and routines test configuration', async ({ page }) => {
    await page.addInitScript(({ constants }) => {
        localStorage.setItem(constants.STORAGE_KEY_ESPS, constants.SINGLE_ESP);
        localStorage.setItem(constants.STORAGE_KEY_DEVICE_CONFIGS, constants.DEVICE_CONFIG_SINGLE_ESP);
        localStorage.setItem(constants.STORAGE_KEY_ROUTINES, constants.ROUTINES_SINGLE_ESP);
    }, { constants: constants });
});

test('simple sensor high event', async ({ page }) => {
    await page.goto('http://127.0.0.1:8080/routines/9c178039-1103-4e7e-a614-d35e2f1ceff4/Routine1');

    // Use event type
    await page.getByTestId('select-event-type').selectOption('SimpleSensorHighEvent');
    await page.getByTestId('select-target-device').selectOption('3');
    await page.getByTestId('input-event-timeout').click();
    await page.getByTestId('input-event-timeout').fill('60');
    await page.getByTestId('button-save-routine').click();

    // Assert routine contains expected event
    await page.getByTestId('button-edit-routine').click();
    await expect(page.getByTestId('select-event-type')).toHaveValue('SimpleSensorHighEvent');
    await expect(page.getByTestId('select-target-device')).toHaveValue('3');
    await expect(page.getByTestId('input-event-timeout')).toHaveValue('60');
});

test('simple sensor low event', async ({ page }) => {
    await page.goto('http://127.0.0.1:8080/routines/9c178039-1103-4e7e-a614-d35e2f1ceff4/Routine1');

    // Use event type
    await page.getByTestId('select-event-type').selectOption('SimpleSensorLowEvent');
    await page.getByTestId('select-target-device').selectOption('3');
    await page.getByTestId('input-event-timeout').click();
    await page.getByTestId('input-event-timeout').fill('60');
    await page.getByTestId('button-save-routine').click();

    // Assert routine contains expected event
    await page.getByTestId('button-edit-routine').click();
    await expect(page.getByTestId('select-event-type')).toHaveValue('SimpleSensorLowEvent');
    await expect(page.getByTestId('select-target-device')).toHaveValue('3');
    await expect(page.getByTestId('input-event-timeout')).toHaveValue('60');
});

test('DS18B20 temperature event', async ({ page }) => {
    await page.goto('http://127.0.0.1:8080/routines/9c178039-1103-4e7e-a614-d35e2f1ceff4/Routine1');

    // Use event type
    await page.getByTestId('select-event-type').selectOption('DS18B20TemperatureEvent');
    await page.getByTestId('select-target-device').selectOption('1');
    await page.getByTestId('select-ds18b20-node').selectOption('TempSensorNode1');
    await page.getByTestId('select-event-operator').selectOption('GreaterThan');
    await page.getByTestId('input-ds18b20-temperature-event-temperature-threshold').click();
    await page.getByTestId('input-ds18b20-temperature-event-temperature-threshold').fill('24');
    await page.getByTestId('input-event-timeout').click();
    await page.getByTestId('input-event-timeout').fill('60');
    await page.getByTestId('button-save-routine').click();

    // Assert routine contains expected event
    await page.getByTestId('button-edit-routine').click();
    await expect(page.getByTestId('select-event-type')).toHaveValue('DS18B20TemperatureEvent');
    await expect(page.getByTestId('select-target-device')).toHaveValue('1');
    await expect(page.getByTestId('select-ds18b20-node')).toHaveValue('TempSensorNode1');
    await expect(page.getByTestId('select-event-operator')).toHaveValue('GreaterThan');
    await expect(page.getByTestId('input-ds18b20-temperature-event-temperature-threshold')).toHaveValue('24');
    await expect(page.getByTestId('input-event-timeout')).toHaveValue('60');
});

test('TDS sensor value event', async ({ page }) => {
    await page.goto('http://127.0.0.1:8080/routines/9c178039-1103-4e7e-a614-d35e2f1ceff4/Routine1');

    // Use event type
    await page.getByTestId('select-event-type').selectOption('TDSSensorValueEvent');
    await page.getByTestId('select-target-device').selectOption('4');
    await page.getByTestId('select-event-operator').selectOption('LessThan');
    await page.getByTestId('input-tds-value-event-tds-threshold').click();
    await page.getByTestId('input-tds-value-event-tds-threshold').fill('100');
    await page.getByTestId('input-event-timeout').click();
    await page.getByTestId('input-event-timeout').fill('60');
    await page.getByTestId('button-save-routine').click();

    // Assert routine contains expected event
    await page.getByTestId('button-edit-routine').click();
    await expect(page.getByTestId('select-event-type')).toHaveValue('TDSSensorValueEvent');
    await expect(page.getByTestId('select-target-device')).toHaveValue('4');
    await expect(page.getByTestId('select-event-operator')).toHaveValue('LessThan');
    await expect(page.getByTestId('input-tds-value-event-tds-threshold')).toHaveValue('100');
    await expect(page.getByTestId('input-event-timeout')).toHaveValue('60');

});



