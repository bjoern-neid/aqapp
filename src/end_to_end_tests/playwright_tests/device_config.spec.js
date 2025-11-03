import { test, expect } from '@playwright/test';
import * as constants from './constants.js';

const NO_PIN_SELECTED = "255";

test('edit simplepump', async ({ page }) => {
    await page.addInitScript(({ constants }) => {
        localStorage.setItem(constants.STORAGE_KEY_ESPS, constants.SINGLE_ESP);
    }, { constants: constants });

    await page.goto('http://127.0.0.1:8080/device-config/9c178039-1103-4e7e-a614-d35e2f1ceff4');

    // Add simple pump
    await page.getByTestId('button-add-simple-pump').click();
    await page.getByTestId('input-device-id').click();
    await page.getByTestId('input-device-id').fill('0');
    await page.getByTestId('input-device-name').click();
    await page.getByTestId('input-device-name').fill('SimplePump1');
    await page.getByTestId('select-device-pin-num').selectOption('5');
    await page.getByTestId('input-simple-pump-throughput').click();
    await page.getByTestId('input-simple-pump-throughput').fill('20');
    await page.getByTestId('button-save-simple-pump').click();
    await expect(page.getByTestId('table-simple-pumps')).toContainText('SimplePump1');

    // Assert pump contains expected values
    await page.getByTestId('button-edit-simple-pump').click();
    await expect(page.getByTestId('input-device-id')).toHaveValue('0');
    await expect(page.getByTestId('input-device-name')).toHaveValue('SimplePump1');
    await expect(page.getByTestId('select-device-pin-num')).toHaveValue('5');
    await expect(page.getByTestId('input-simple-pump-throughput')).toHaveValue('20');
    await page.getByTestId('button-save-simple-pump').click();

    // Assert remove pump works
    await page.getByTestId('button-remove-simple-pump').click();
    await page.getByTestId('button-confirm-dialog-yes').click();
    await expect(page.getByTestId('table-simple-pumps')).not.toContainText('SimplePump1');
});

test('add DS18B20 master', async ({ page }) => {
    await page.addInitScript(({ constants }) => {
        localStorage.setItem(constants.STORAGE_KEY_ESPS, constants.SINGLE_ESP);
    }, { constants: constants });

    await page.goto('http://127.0.0.1:8080/device-config/9c178039-1103-4e7e-a614-d35e2f1ceff4');

    // Add sensor
    await page.getByTestId('button-add-temperature-sensor').click();
    await page.getByTestId('input-device-id').click();
    await page.getByTestId('input-device-id').fill('0');
    await page.getByTestId('input-device-name').click();
    await page.getByTestId('input-device-name').fill('TemperatureSensor1');
    await page.getByTestId('select-device-pin-num').selectOption('5');
    await page.getByTestId('button-save-ds18b20-master').click();
    await expect(page.getByTestId('table-temperature-sensors')).toContainText('TemperatureSensor1');

    // Assert sensor contains expected values
    await page.getByTestId('button-edit-temperature-sensor').click();
    await expect(page.getByTestId('input-device-id')).toHaveValue('0');
    await expect(page.getByTestId('input-device-name')).toHaveValue('TemperatureSensor1');
    await expect(page.getByTestId('select-device-pin-num')).toHaveValue('5');

    // Add node to sensor
    await page.getByTestId('button-save-ds18b20-master').click();
    await page.getByTestId('button-temperature-sensor-node-config').click();
    await page.getByTestId('button-add-ds18b20-node').click();
    await page.getByTestId('input-ds18b20-node-name').click();
    await page.getByTestId('input-ds18b20-node-name').fill('Node1');
    await page.getByTestId('input-ds18b20-node-rom-code').click();
    await page.getByTestId('input-ds18b20-node-rom-code').fill('1234');
    await page.getByTestId('select-ds18b20-node-measure-resolution').selectOption('3');
    await page.getByTestId('button-save-ds18b20-node').click();
    await expect(page.getByTestId('table-ds18b20-nodes')).toContainText('Node1');

    // Assert node to contain expected values
    await page.getByTestId('button-edit-ds18b20-node').click();
    await expect(page.getByTestId('input-ds18b20-node-name')).toHaveValue('Node1');
    await expect(page.getByTestId('input-ds18b20-node-rom-code')).toHaveValue('1234');
    await expect(page.getByTestId('select-ds18b20-node-measure-resolution')).toHaveValue('3');
    await page.getByTestId('button-save-ds18b20-node').click();

    // Assert remove node works
    await page.getByTestId('button-remove-ds18b20-node').click();
    await page.getByTestId('button-confirm-dialog-yes').click();
    await expect(page.getByTestId('table-ds18b20-nodes')).not.toContainText('Node1');
    await page.getByTestId('button-ds18b20-nodes-finish').click();

    // Assert remove sensor works
    await page.getByTestId('button-remove-temperature-sensor').click();
    await page.getByTestId('button-confirm-dialog-yes').click();
    await expect(page.getByTestId('table-temperature-sensors')).not.toContainText('TemperatureSensor1');
});

test('edit simple sensor', async ({ page }) => {
    await page.addInitScript(({ constants }) => {
        localStorage.setItem(constants.STORAGE_KEY_ESPS, constants.SINGLE_ESP);
    }, { constants: constants });

    await page.goto('http://127.0.0.1:8080/device-config/9c178039-1103-4e7e-a614-d35e2f1ceff4');

    // Add simple sensor
    await page.getByTestId('button-add-simple-sensor').click();
    await page.getByTestId('input-device-id').click();
    await page.getByTestId('input-device-id').fill('0');
    await page.getByTestId('input-device-name').click();
    await page.getByTestId('input-device-name').fill('SimpleSensor1');
    await page.getByTestId('select-device-pin-num').selectOption('5');
    await page.getByTestId('button-save-simple-sensor').click();
    await expect(page.getByTestId('table-simple-sensors')).toContainText('SimpleSensor1');

    // Assert sensor contains expected values
    await page.getByTestId('button-edit-simple-sensor').click();
    await expect(page.getByTestId('input-device-id')).toHaveValue('0');
    await expect(page.getByTestId('input-device-name')).toHaveValue('SimpleSensor1');
    await expect(page.getByTestId('select-device-pin-num')).toHaveValue('5');
    await page.getByTestId('button-save-simple-sensor').click();

    // Assert remove sensor works
    await page.getByTestId('button-remove-simple-sensor').click();
    await page.getByTestId('button-confirm-dialog-yes').click();
    await expect(page.getByTestId('table-simple-sensors')).not.toContainText('SimpleSensor1');
});

test('edit TDS sensor', async ({ page }) => {
    await page.addInitScript(({ constants }) => {
        localStorage.setItem(constants.STORAGE_KEY_ESPS, constants.SINGLE_ESP);
        localStorage.setItem(constants.STORAGE_KEY_DEVICE_CONFIGS, constants.DEVICE_CONFIG_SINGLE_ESP);
    }, { constants: constants });

    await page.goto('http://127.0.0.1:8080/device-config/9c178039-1103-4e7e-a614-d35e2f1ceff4');
    let ds18b20 = constants.DEVICE_CONFIG_SINGLE_ESP_JSON.ds18b20[0];

    // Add TDS sensor
    await page.getByTestId('button-add-tds-sensor').click();
    await page.getByTestId('input-device-id').click();
    await page.getByTestId('input-device-id').fill('10');
    await page.getByTestId('input-device-name').click();
    await page.getByTestId('input-device-name').fill('TDS_Sensor1');
    await page.getByTestId('select-device-pin-num').selectOption('15');
    await page.getByTestId('select-tds-sensor-attenuation').selectOption('DB2_5');
    await page.getByTestId('select-tds-sensor-resolution').selectOption('R10');
    await page.getByTestId('select-target-device').selectOption(ds18b20.id);
    await page.getByTestId('select-ds18b20-node').selectOption(ds18b20.nodes[0].name);
    await page.getByTestId('button-save-tds-sensor').click();
    await expect(page.getByTestId('table-tds-sensors')).toContainText('TDS_Sensor1');

    // Assert TDS sensor has expected values
    await page.getByTestId('button-edit-tds-sensor').nth(1).click();
    await expect(page.getByTestId('input-device-id')).toHaveValue('10');
    await expect(page.getByTestId('input-device-name')).toHaveValue('TDS_Sensor1');
    await expect(page.getByTestId('select-device-pin-num')).toHaveValue('15');
    await expect(page.getByTestId('select-tds-sensor-attenuation')).toHaveValue('DB2_5');
    await expect(page.getByTestId('select-tds-sensor-resolution')).toHaveValue('R10');
    await expect(page.getByTestId('select-target-device')).toHaveValue(ds18b20.id);
    await expect(page.getByTestId('select-ds18b20-node')).toHaveValue(ds18b20.nodes[0].name);
    await expect(page.getByTestId('checkbox-tds-sensor-use-static-temperature')).not.toBeChecked();

    // Static temperature setting
    await page.getByTestId('checkbox-tds-sensor-use-static-temperature').check();
    await page.getByTestId('input-tds-sensor-static-temperature').click();
    await page.getByTestId('input-tds-sensor-static-temperature').fill('20');
    await page.getByTestId('button-save-tds-sensor').click();
    await page.getByTestId('button-edit-tds-sensor').nth(1).click();
    await expect(page.getByTestId('checkbox-tds-sensor-use-static-temperature')).toBeChecked();
    await expect(page.getByTestId('input-tds-sensor-static-temperature')).toHaveValue('20');
    await page.getByTestId('button-save-tds-sensor').click();

    // Remove TDS sensor
    await page.getByTestId('button-remove-tds-sensor').nth(1).click();
    await page.getByTestId('button-confirm-dialog-yes').click();
    await expect(page.getByTestId('table-tds-sensors')).not.toContainText('TDS_Sensor1');
});

test('edit demultiplexer', async ({ page }) => {
    await page.addInitScript(({ constants }) => {
        localStorage.setItem(constants.STORAGE_KEY_ESPS, constants.SINGLE_ESP);
    }, { constants: constants });

    await page.goto('http://127.0.0.1:8080/device-config/9c178039-1103-4e7e-a614-d35e2f1ceff4');

    // Add demultiplexer
    await page.getByTestId('button-add-demultiplexer').click();
    await page.getByTestId('input-device-id').click();
    await page.getByTestId('input-device-id').fill('0');
    await page.getByTestId('input-device-name').click();
    await page.getByTestId('input-device-name').fill('Demux1');
    await page.getByTestId('select-demultiplexer-sig-pin-num').selectOption('5');
    await page.getByTestId('select-demultiplexer-additional-select-pin-num').selectOption('15');
    await page.getByTestId('button-demultiplexer-add-select-pin').click();
    await page.getByTestId('select-demultiplexer-additional-select-pin-num').selectOption('16');
    await page.getByTestId('button-demultiplexer-add-select-pin').click();
    await page.getByTestId('select-demultiplexer-additional-select-pin-num').selectOption('17');
    await page.getByTestId('button-demultiplexer-add-select-pin').click();
    await page.getByTestId('select-demultiplexer-additional-select-pin-num').selectOption('18');
    await page.getByTestId('button-demultiplexer-add-select-pin').click();
    await page.getByRole('row', { name: '15 Remove' }).getByTestId('button-demultiplexer-remove-select-pin').click();
    await page.getByTestId('button-demultiplexer-save').click();
    await expect(page.getByTestId('table-demultiplexers')).toContainText('Demux1');

    // Assert demultiplexer contains expected values
    await page.getByTestId('button-edit-demultiplexer').click();
    await expect(page.getByTestId('input-device-id')).toHaveValue('0');
    await expect(page.getByTestId('input-device-name')).toHaveValue('Demux1');
    await expect(page.getByTestId('select-demultiplexer-en-pin-num').first()).toHaveValue(NO_PIN_SELECTED);
    await expect(page.getByTestId('select-demultiplexer-sig-pin-num')).toHaveValue('5');
    await expect(page.getByTestId('table-demultiplexer-select-pins')).not.toContainText('15');
    await expect(page.getByTestId('table-demultiplexer-select-pins')).toContainText('16');
    await expect(page.getByTestId('table-demultiplexer-select-pins')).toContainText('17');
    await expect(page.getByTestId('table-demultiplexer-select-pins')).toContainText('18');
    await page.getByTestId('button-demultiplexer-save').click();

    // Add simple pump using the demultiplexer
    await page.getByTestId('button-add-simple-pump').click();
    await page.getByTestId('input-device-id').click();
    await page.getByTestId('input-device-id').fill('1');
    await page.getByTestId('input-device-name').click();
    await page.getByTestId('input-device-name').fill('SimplePump1');
    await page.getByRole('checkbox', { name: 'Connect to demultiplexer' }).check();
    await page.getByTestId('select-demultiplexer').selectOption('0');
    await page.getByTestId('input-demultiplexer-output-number').click();
    await page.getByTestId('input-demultiplexer-output-number').fill('2');
    await page.getByTestId('input-simple-pump-throughput').click();
    await page.getByTestId('input-simple-pump-throughput').fill('20');
    await page.getByTestId('button-save-simple-pump').click();

    // Assert simple pump contains expected demultiplexer values
    await page.getByTestId('button-edit-simple-pump').click();
    await expect(page.getByRole('checkbox', { name: 'Connect to demultiplexer' })).toBeChecked();
    await expect(page.getByTestId('select-demultiplexer')).toHaveValue('0');
    await expect(page.getByTestId('input-demultiplexer-output-number')).toHaveValue('2');
    await page.getByTestId('button-save-simple-pump').click();


    // Assert remove demultiplexer works
    await page.getByTestId('button-remove-demultiplexer').click();
    await page.getByTestId('button-confirm-dialog-yes').click();
    await expect(page.getByTestId('table-demultiplexers')).not.toContainText('Demux1');

    // Assert editing simple pump shows error if used demultiplexer is removed
    await page.getByTestId('button-edit-simple-pump').click();
    await expect(page.getByRole('checkbox', { name: 'Connect to demultiplexer' })).not.toBeChecked();
    await page.getByTestId('button-save-simple-pump').click();
    await expect(page.getByTestId('message-error')).toBeVisible();
});

test('pin number / demultiplexer validation', async ({ page }) => {
    await page.addInitScript(({ constants }) => {
        localStorage.setItem(constants.STORAGE_KEY_ESPS, constants.SINGLE_ESP);
    }, { constants: constants });

    await page.goto('http://127.0.0.1:8080/device-config/9c178039-1103-4e7e-a614-d35e2f1ceff4');

    // Pin number
    await page.getByTestId('button-add-simple-pump').click();
    await page.getByTestId('input-device-id').click();
    await page.getByTestId('input-device-id').fill('0');
    await page.getByTestId('input-device-name').click();
    await page.getByTestId('input-device-name').fill('SimplePump1');
    await page.getByTestId('input-simple-pump-throughput').click();
    await page.getByTestId('input-simple-pump-throughput').fill('20');
    await page.getByTestId('button-save-simple-pump').click();
    await expect(page.getByTestId('message-error')).toBeVisible();

    // Demultiplexer
    await page.getByRole('checkbox', { name: 'Connect to demultiplexer' }).check();
    await page.getByTestId('input-demultiplexer-output-number').click();
    await page.getByTestId('input-demultiplexer-output-number').fill('2');
    await page.getByTestId('button-save-simple-pump').click();
    await expect(page.getByTestId('message-error')).toBeVisible();
});

test('demultiplexer pin numbers validation', async ({ page }) => {
    await page.addInitScript(({ constants }) => {
        localStorage.setItem(constants.STORAGE_KEY_ESPS, constants.SINGLE_ESP);
    }, { constants: constants });

    await page.goto('http://127.0.0.1:8080/device-config/9c178039-1103-4e7e-a614-d35e2f1ceff4');

    // No signal pin and no select pins selected
    await page.getByTestId('button-add-demultiplexer').click();
    await page.getByTestId('input-device-id').click();
    await page.getByTestId('input-device-id').fill('0');
    await page.getByTestId('input-device-name').click();
    await page.getByTestId('input-device-name').fill('Demultiplexer1');
    await page.getByTestId('button-demultiplexer-save').click();
    // Two error messages for signal pin and select pin numbers 
    const errorMessages = page.getByTestId('message-error');
    await expect(errorMessages.nth(0)).toBeVisible();
    await expect(errorMessages.nth(1)).toBeVisible();

    // Less than 2 select pins specified
    await page.getByTestId('select-demultiplexer-sig-pin-num').selectOption('5');
    await page.getByTestId('select-demultiplexer-additional-select-pin-num').selectOption('15');
    await page.getByTestId('button-demultiplexer-add-select-pin').click();
    await page.getByTestId('button-demultiplexer-save').click();
    await expect(page.getByTestId('message-error')).toBeVisible();

    // Valid pins selected
    await page.getByTestId('select-demultiplexer-additional-select-pin-num').selectOption('16');
    await page.getByTestId('button-demultiplexer-add-select-pin').click();
    await page.getByTestId('button-demultiplexer-save').click();
    await expect(page.getByTestId('message-error')).not.toBeVisible();
});

test('edit AQLight', async ({ page }) => {
    await page.addInitScript(({ constants }) => {
        localStorage.setItem(constants.STORAGE_KEY_ESPS, constants.SINGLE_ESP);
    }, { constants: constants });

    await page.goto('http://127.0.0.1:8080/device-config/9c178039-1103-4e7e-a614-d35e2f1ceff4');

    // Add AQLight master
    await page.getByTestId('button-add-aqlight-master').click();
    await page.getByTestId('input-device-name').click();
    await page.getByTestId('input-device-name').fill('AQLightMaster1');
    await page.getByTestId('select-aqlight-master-rx-pin-num').selectOption('13');
    await page.getByTestId('select-aqlight-master-tx-pin-num').selectOption('14');
    await page.getByTestId('button-save-aqlight-master').click();
    await expect(page.getByTestId('table-aqlight-masters')).toContainText('AQLightMaster1');

    // Assert AQLight master contains expected values
    await page.getByTestId('button-edit-aqlight-master').click();
    await expect(page.getByTestId('input-device-name')).toHaveValue('AQLightMaster1');
    await expect(page.getByTestId('select-aqlight-master-rx-pin-num')).toHaveValue('13');
    await expect(page.getByTestId('select-aqlight-master-tx-pin-num')).toHaveValue('14');
    await expect(page.getByTestId('select-aqlight-master-rs-485-pin-num')).toHaveValue(NO_PIN_SELECTED);
    await page.getByTestId('button-save-aqlight-master').click();

    // Add node
    await page.getByTestId('button-aqlight-master-node-config').click();
    await page.getByTestId('button-add-aqlight-node').click();
    await page.getByTestId('input-aqlight-node-name').click();
    await page.getByTestId('input-aqlight-node-name').fill('Node1');
    await page.getByTestId('input-aqlight-node-address').click();
    await page.getByTestId('input-aqlight-node-address').fill('1');
    await page.getByTestId('button-save-aqlight-node').click();
    await expect(page.getByTestId('table-aqlight-nodes')).toContainText('Node1');

    // Assert node contains expected values
    await page.getByTestId('button-edit-aqlight-node').click();
    await expect(page.getByTestId('input-aqlight-node-name')).toHaveValue('Node1');
    await expect(page.getByTestId('input-aqlight-node-address')).toHaveValue('1');
    await page.getByTestId('button-save-aqlight-node').click();

    // Assert delete node works
    await page.getByTestId('button-remove-aqlight-node').click();
    await page.getByTestId('button-confirm-dialog-yes').click();
    await expect(page.getByTestId('table-aqlight-nodes')).not.toContainText('Node1');
    await page.getByTestId('button-aqlight-nodes-finish').click();

    // Assert delete AQLight master works<>
    await page.getByTestId('button-remove-aqlight-master').click();
    await page.getByTestId('button-confirm-dialog-yes').click();
    await expect(page.getByTestId('table-aqlight-masters')).not.toContainText('AQLightMaster1');
});

test('AQLight modbus consistency', async ({ page }) => {
    await page.addInitScript(({ constants }) => {
        localStorage.setItem(constants.STORAGE_KEY_ESPS, constants.SINGLE_ESP);
        localStorage.setItem(constants.STORAGE_KEY_DEVICE_CONFIGS, constants.DEVICE_CONFIG_SINGLE_ESP);
    }, { constants: constants });

    await page.goto('http://127.0.0.1:8080/device-config/9c178039-1103-4e7e-a614-d35e2f1ceff4');

    // Add second AQLight master
    await page.getByTestId('button-add-aqlight-master').click();
    await page.getByTestId('input-device-name').click();
    await page.getByTestId('input-device-name').fill('AQLightMaster2');

    // Assert second AQLight master re-uses modbus pin configuration of existing master
    let existing_aqlight = constants.DEVICE_CONFIG_SINGLE_ESP_JSON.aqlight[0];
    await expect(page.getByTestId('select-aqlight-master-rx-pin-num')).toHaveValue(existing_aqlight.rx);
    await expect(page.getByTestId('select-aqlight-master-tx-pin-num')).toHaveValue(existing_aqlight.tx);
    await expect(page.getByTestId('select-aqlight-master-rs-485-pin-num')).toHaveValue(NO_PIN_SELECTED);

    // Modify modbus pin configuration
    await page.getByTestId('select-aqlight-master-tx-pin-num').selectOption('15');
    await page.getByTestId('select-aqlight-master-rs-485-pin-num').selectOption('16');
    await page.getByTestId('button-save-aqlight-master').click();

    // Assert previously existing AQLight master now also uses changed modbus pin configuration
    await page.getByRole('row', { name: 'AQLightMaster1 2 Edit Nodes' }).getByTestId('button-edit-aqlight-master').click();
    await expect(page.getByTestId('select-aqlight-master-rx-pin-num')).toHaveValue(existing_aqlight.rx);
    await expect(page.getByTestId('select-aqlight-master-tx-pin-num')).toHaveValue('15');
    await expect(page.getByTestId('select-aqlight-master-rs-485-pin-num')).toHaveValue('16');
});