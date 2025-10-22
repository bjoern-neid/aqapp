import { test, expect } from '@playwright/test';
import * as constants from './constants.js';
import { cp } from 'fs';

test('create routine', async ({ page }) => {
  await page.addInitScript(({ constants }) => {
    localStorage.setItem(constants.STORAGE_KEY_ESPS, constants.SINGLE_ESP);
    localStorage.setItem(constants.STORAGE_KEY_DEVICE_CONFIGS, constants.DEVICE_CONFIG_SINGLE_ESP);
  }, { constants: constants });

  let simple_pump_id = constants.DEVICE_CONFIG_SINGLE_ESP_JSON.simple_pumps[0].id;
  let ds18b20 = constants.DEVICE_CONFIG_SINGLE_ESP_JSON.ds18b20[0];

  // Create routine
  await page.goto('http://127.0.0.1:8080/routines/9c178039-1103-4e7e-a614-d35e2f1ceff4');
  await page.getByTestId('button-add-routine').click();
  await page.getByTestId('input-routine-name').click();
  await page.getByTestId('input-routine-name').fill('Routine1');
  await page.getByTestId('select-event-type').selectOption('ClockEvent');
  await page.getByTestId('select-frequency').selectOption('Monthly');
  await page.getByTestId('input-datetime').click();
  await page.getByTestId('input-datetime').fill('2025-01-01T13:00');
  await page.getByTestId('button-add-sequential-action').click();
  await page.getByTestId('select-action-type').selectOption('SimplePumpAmountAction');
  await page.getByTestId('select-target-device').selectOption(simple_pump_id);
  await page.getByTestId('input-simple-pump-amount-action-amount').click();
  await page.getByTestId('input-simple-pump-amount-action-amount').fill('20');
  await page.getByTestId('button-routine-submit-action').click();
  await page.getByTestId('button-add-parallel-action').click();
  await page.getByTestId('select-action-type').selectOption('DS18B20NotifyTemperatureAction');
  await page.getByTestId('select-target-device').selectOption('1');
  await page.getByTestId('select-ds18b20-node').selectOption(ds18b20.nodes[0].name);
  await page.getByTestId('button-routine-submit-action').click();
  await page.getByTestId('button-save-routine').click();
  await expect(page.getByTestId('table-routines')).toContainText('Routine1');

  // Assert routine contains expected values
  await page.getByTestId('button-edit-routine').click();
  await expect(page.getByTestId('select-event-type')).toHaveValue('ClockEvent');
  await expect(page.getByTestId('select-frequency')).toHaveValue('Monthly');
  await expect(page.getByTestId('input-datetime')).toHaveValue('2025-01-01T13:00');
  await page.getByTestId('button-edit-action').nth(0).click();
  await expect(page.getByTestId('select-action-type')).toHaveValue('SimplePumpAmountAction');
  await expect(page.getByTestId('select-target-device')).toHaveValue(simple_pump_id);
  await expect(page.getByTestId('input-simple-pump-amount-action-amount')).toHaveValue('20');
  await page.getByTestId('button-routine-discard-action').click();
  await page.getByTestId('button-edit-action').nth(1).click();
  await expect(page.getByTestId('select-action-type')).toHaveValue('DS18B20NotifyTemperatureAction');
  await expect(page.getByTestId('select-target-device')).toHaveValue(ds18b20.id);
  await expect(page.getByTestId('select-ds18b20-node')).toHaveValue(ds18b20.nodes[0].name);
  await page.getByTestId('button-routine-discard-action').click();
  await page.getByTestId('button-save-routine').click();

  // Assert delete routine works
  await page.getByTestId('button-delete-routine').click();
  await page.getByTestId('button-confirm-dialog-yes').click();
  await expect(page.getByTestId('table-routines')).not.toContainText('Routine1');
});
