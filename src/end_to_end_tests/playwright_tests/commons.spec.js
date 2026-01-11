import { test, expect } from '@playwright/test';
import * as constants from './constants.js';

test('JSON editor', async ({ page }) => {
    await page.addInitScript(({ constants }) => {
        localStorage.setItem(constants.STORAGE_KEY_ESPS, constants.SINGLE_ESP);
    }, { constants: constants });

    await page.goto('http://127.0.0.1:8080/actions');

    // Setup clock event in GUI
    let initialFrequencyType = 'Hourly';
    await page.getByTestId('select-esp').selectOption('9c178039-1103-4e7e-a614-d35e2f1ceff4');
    await page.getByTestId('select-action-type').selectOption('SimplePumpUntilEventAction');
    await page.getByTestId('select-event-type').selectOption('ClockEvent');
    await page.getByTestId('select-frequency').selectOption(initialFrequencyType);

    // Change frequency type to illegal value
    await page.getByTestId('button-edit-event-edit-in-json-editor').click();
    await page.getByTestId('input-json-editor-json').fill(`{
        "event_type": "ClockEvent",
        "event": null,
        "event_2": null,
        "event_target_id": null,
        "event_timeout": 0,
        "clock_event_year": 2025,
        "clock_event_month": 10,
        "clock_event_day": 27,
        "clock_event_hour": 10,
        "clock_event_minute": 27,
        "clock_event_second": 31,
        "clock_event_frequency": "NonExistingFrequency",
        "ds18b20_temperature_event_node_name": null,
        "ds18b20_temperature_event_operator": null,
        "ds18b20_temperature_event_temperature_threshold": null,
        "tds_sensor_value_event_operator": null,
        "tds_sensor_value_event_tds_threshold": null
    }`);
    await page.getByTestId('button-json-editor-switch-to-gui-editor').click();
    // Assert JSON parse error is shown in GUI
    await expect(page.getByTestId('message-error')).toBeVisible();
    // Assert erroneous values from JSON editor are not submitted
    await page.getByTestId('button-json-editor-discard').click();
    await page.getByTestId('button-confirm-dialog-yes').click();
    await expect(page.getByTestId('select-frequency')).toHaveValue(initialFrequencyType);


    // Change frequency type to allowed value in JSON editor
    await page.getByTestId('button-edit-event-edit-in-json-editor').click();
    let newFrequencyType = "Monthly"
    await page.getByTestId('input-json-editor-json').fill(`{
        "event_type": "ClockEvent",
        "event": null,
        "event_2": null,
        "event_target_id": null,
        "event_timeout": 0,
        "clock_event_year": 2025,
        "clock_event_month": 10,
        "clock_event_day": 27,
        "clock_event_hour": 10,
        "clock_event_minute": 27,
        "clock_event_second": 31,
        "clock_event_frequency": "${newFrequencyType}",
        "ds18b20_temperature_event_node_name": null,
        "ds18b20_temperature_event_operator": null,
        "ds18b20_temperature_event_temperature_threshold": null,
        "tds_sensor_value_event_operator": null,
        "tds_sensor_value_event_tds_threshold": null
    }`);
    // Assert valid JSON editor content is submitted
    await page.getByTestId('button-json-editor-switch-to-gui-editor').click();
    await expect(page.getByTestId('select-frequency')).toHaveValue(newFrequencyType);
});