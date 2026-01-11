import { test, expect } from '@playwright/test';
import * as constants from './constants.js';

test.beforeEach('Load ESP, devices and routines test configuration', async ({ page }) => {
    await page.addInitScript(({ constants }) => {
        localStorage.setItem(constants.STORAGE_KEY_ESPS, constants.SINGLE_ESP);
        localStorage.setItem(constants.STORAGE_KEY_DEVICE_CONFIGS, constants.DEVICE_CONFIG_SINGLE_ESP);
        localStorage.setItem(constants.STORAGE_KEY_ROUTINES, constants.ROUTINES_SINGLE_ESP);
    }, { constants: constants });
});

test('simple pump amount action', async ({ page }) => {
    await page.goto('http://127.0.0.1:8080/routines/9c178039-1103-4e7e-a614-d35e2f1ceff4');

    // Use action type
    await page.getByTestId('button-edit-routine').click();
    await page.getByTestId('button-edit-action').click();
    await page.getByTestId('select-action-type').selectOption('SimplePumpAmountAction');
    await page.getByTestId('select-target-device').selectOption('0');
    await page.getByTestId('input-simple-pump-amount-action-amount').click();
    await page.getByTestId('input-simple-pump-amount-action-amount').fill('20');
    await page.getByTestId('button-routine-submit-action').click();
    await page.getByTestId('button-save-routine').click();

    // Assert routine contains expected action
    await page.getByTestId('button-edit-routine').click();
    await page.getByTestId('button-edit-action').click();
    await expect(page.getByTestId('select-action-type')).toHaveValue('SimplePumpAmountAction');
    await expect(page.getByTestId('select-target-device')).toHaveValue('0');
    await expect(page.getByTestId('input-simple-pump-amount-action-amount')).toHaveValue('20');
});

test('DS18B20 notify temperature action', async ({ page }) => {
    await page.goto('http://127.0.0.1:8080/routines/9c178039-1103-4e7e-a614-d35e2f1ceff4');

    // Use action type
    await page.getByTestId('button-edit-routine').click();
    await page.getByTestId('button-edit-action').click();
    await page.getByTestId('select-action-type').selectOption('DS18B20NotifyTemperatureAction');
    await page.getByTestId('select-target-device').selectOption('1');
    await page.getByTestId('select-ds18b20-node').selectOption('TempSensorNode1');
    await page.getByTestId('checkbox-notification-target-0').check();
    await page.getByTestId('button-routine-submit-action').click();
    await page.getByTestId('button-save-routine').click();

    // Assert routine contains expected action
    await page.getByTestId('button-edit-routine').click();
    await page.getByTestId('button-edit-action').click();
    await expect(page.getByTestId('select-action-type')).toHaveValue('DS18B20NotifyTemperatureAction');
    await expect(page.getByTestId('select-target-device')).toHaveValue('1');
    await expect(page.getByTestId('select-ds18b20-node')).toHaveValue('TempSensorNode1');
    await expect(page.getByTestId('checkbox-notification-target-0')).toBeChecked();
});

test('notify action', async ({ page }) => {
    await page.goto('http://127.0.0.1:8080/routines/9c178039-1103-4e7e-a614-d35e2f1ceff4');

    // Use action type
    await page.getByTestId('button-edit-routine').click();
    await page.getByTestId('button-edit-action').click();
    await page.getByTestId('select-action-type').selectOption('NotifyAction');
    await page.getByTestId('input-notify-action-message').click();
    await page.getByTestId('input-notify-action-message').fill('TestMessage');
    await page.getByTestId('select-severity-level').selectOption('Warning');
    await page.getByTestId('input-notify-action-source').click();
    await page.getByTestId('input-notify-action-source').fill('Test');
    await page.getByTestId('checkbox-notification-target-0').check();
    await page.getByTestId('button-routine-submit-action').click();
    await page.getByTestId('button-save-routine').click();

    // Assert routine contains expected action
    await page.getByTestId('button-edit-routine').click();
    await page.getByTestId('button-edit-action').click();
    await expect(page.getByTestId('select-action-type')).toHaveValue('NotifyAction');
    await expect(page.getByTestId('input-notify-action-message')).toHaveValue('TestMessage');
    await expect(page.getByTestId('select-severity-level')).toHaveValue('Warning');
    await expect(page.getByTestId('input-notify-action-source')).toHaveValue('Test');
    await expect(page.getByTestId('checkbox-notification-target-0')).toBeChecked();
});

test('simple pump until event action', async ({ page }) => {
    await page.goto('http://127.0.0.1:8080/routines/9c178039-1103-4e7e-a614-d35e2f1ceff4');

    // Use action type
    await page.getByTestId('button-edit-routine').click();
    await page.getByTestId('button-edit-action').click();
    await page.getByTestId('select-action-type').selectOption('SimplePumpUntilEventAction');
    await page.getByTestId('select-target-device').selectOption('0');
    await page.getByTestId('select-event-type').nth(1).selectOption('SimpleSensorHighEvent');
    await page.getByTestId('select-target-device').nth(1).selectOption('3');
    await page.getByTestId('input-event-timeout').click();
    await page.getByTestId('input-event-timeout').fill('120');
    await page.getByTestId('button-routine-submit-action').click();
    await page.getByTestId('button-save-routine').click();

    // Assert routine contains expected action
    await page.getByTestId('button-edit-routine').click();
    await page.getByText('Simple pump until eventEditDelete').click();
    await page.getByTestId('button-edit-action').click();
    await expect(page.getByTestId('select-action-type')).toHaveValue('SimplePumpUntilEventAction');
    await expect(page.getByTestId('select-target-device').first()).toHaveValue('0');
    await expect(page.getByTestId('select-event-type').nth(1)).toHaveValue('SimpleSensorHighEvent');
    await expect(page.getByTestId('select-target-device').nth(1)).toHaveValue('3');
    await expect(page.getByTestId('input-event-timeout')).toHaveValue('120');
});

test('TDS sensor notify value action', async ({ page }) => {
    await page.goto('http://127.0.0.1:8080/routines/9c178039-1103-4e7e-a614-d35e2f1ceff4');

    // Use action type
    await page.getByTestId('button-edit-routine').click();
    await page.getByTestId('button-edit-action').click();
    await page.getByTestId('select-action-type').selectOption('TDSSensorNotifyValueAction');
    await page.getByTestId('select-target-device').selectOption('4');
    await page.getByTestId('checkbox-notification-target-0').check();
    await page.getByTestId('button-routine-submit-action').click();
    await page.getByTestId('button-save-routine').click();

    // Assert routine contains expected action
    await page.getByTestId('button-edit-routine').click();
    await page.getByTestId('button-edit-action').click();
    await expect(page.getByTestId('select-action-type')).toHaveValue('TDSSensorNotifyValueAction');
    await expect(page.getByTestId('select-target-device')).toHaveValue('4');
    await expect(page.getByTestId('checkbox-notification-target-0')).toBeChecked();
});

test('AQLight set duty action', async ({ page }) => {
    await page.goto('http://127.0.0.1:8080/routines/9c178039-1103-4e7e-a614-d35e2f1ceff4');

    // Use action type
    await page.getByTestId('button-edit-routine').click();
    await page.getByTestId('button-edit-action').click();
    await page.getByTestId('select-action-type').selectOption('AQLightSetDutyAction');
    await page.getByTestId('select-target-device').selectOption('2');
    await page.getByTestId('select-aqlight-node').selectOption('1');
    await page.getByTestId('select-aqlight-led-group').selectOption('All');
    await page.getByTestId('range-slider').first().fill('220');
    await page.getByTestId('range-slider').nth(1).fill('200');
    await page.getByTestId('range-slider-input').nth(2).click();
    await page.getByTestId('range-slider-input').nth(2).fill('160');
    await page.locator('input[type="color"]').click();
    await page.locator('input[type="color"]').fill('#00fbff');
    await page.getByTestId('button-routine-submit-action').click();
    await page.getByTestId('button-save-routine').click();

    // Assert routine contains expected action
    await page.getByTestId('button-edit-routine').click();
    await page.getByTestId('button-edit-action').click();
    await expect(page.getByTestId('select-action-type')).toHaveValue('AQLightSetDutyAction');
    await expect(page.getByTestId('select-target-device')).toHaveValue('2');
    await expect(page.getByTestId('select-aqlight-node')).toHaveValue('1');
    await expect(page.getByTestId('select-aqlight-led-group')).toHaveValue('All');

    // Assert range sliders and textual inputs sync their values
    await expect(page.getByTestId('range-slider').first()).toHaveValue('220');
    await expect(page.getByTestId('range-slider-input').first()).toHaveValue('220');
    await expect(page.getByTestId('range-slider').nth(1)).toHaveValue('200');
    await expect(page.getByTestId('range-slider-input').nth(1)).toHaveValue('200');
    await expect(page.getByTestId('range-slider').nth(2)).toHaveValue('160');
    await expect(page.getByTestId('range-slider-input').nth(2)).toHaveValue('160');

    await expect(page.locator('input[type="color"]')).toHaveValue('#00fbff');
});

test('AQLight set mode action', async ({ page }) => {
    await page.goto('http://127.0.0.1:8080/routines/9c178039-1103-4e7e-a614-d35e2f1ceff4');

    // Use action type
    await page.getByTestId('button-edit-routine').click();
    await page.getByTestId('button-edit-action').click();
    await page.getByTestId('select-action-type').selectOption('AQLightSetModeAction');
    await page.getByTestId('select-target-device').selectOption('2');
    await page.getByTestId('select-aqlight-node').selectOption('1');
    await page.getByTestId('select-aqlight-led-group').selectOption('RGB');
    await page.getByTestId('select-aqlight-mode').selectOption('On');
    await page.getByTestId('button-routine-submit-action').click();
    await page.getByTestId('button-save-routine').click();

    // Assert routine contains expected action
    await page.getByTestId('button-edit-routine').click();
    await page.getByTestId('button-edit-action').click();
    await expect(page.getByTestId('select-action-type')).toHaveValue('AQLightSetModeAction');
    await expect(page.getByTestId('select-target-device')).toHaveValue('2');
    await expect(page.getByTestId('select-aqlight-node')).toHaveValue('1');
    await expect(page.getByTestId('select-aqlight-led-group')).toHaveValue('RGB');
    await expect(page.getByTestId('select-aqlight-mode')).toHaveValue('On');
});

test('AQLight notify input registers action', async ({ page }) => {
    await page.goto('http://127.0.0.1:8080/routines/9c178039-1103-4e7e-a614-d35e2f1ceff4');

    // Use action type
    await page.getByTestId('button-edit-routine').click();
    await page.getByTestId('button-edit-action').click();
    await page.getByTestId('select-action-type').selectOption('AQLightNotifyInputRegistersAction');
    await page.getByTestId('select-target-device').selectOption('2');
    await page.getByTestId('select-aqlight-node').selectOption('1');
    await page.getByTestId('checkbox-notification-target-0').check();
    await page.getByTestId('button-routine-submit-action').click();
    await page.getByTestId('button-save-routine').click();

    // Assert routine contains expected action
    await page.getByTestId('button-edit-routine').click();
    await page.getByTestId('button-edit-action').click();
    await expect(page.getByTestId('select-action-type')).toHaveValue('AQLightNotifyInputRegistersAction');
    await expect(page.getByTestId('select-target-device')).toHaveValue('2');
    await expect(page.getByTestId('select-aqlight-node')).toHaveValue('1');
    await expect(page.getByTestId('checkbox-notification-target-0')).toBeChecked();
});