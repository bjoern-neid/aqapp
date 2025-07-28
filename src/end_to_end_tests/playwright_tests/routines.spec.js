// @ts-check
import { test, expect } from '@playwright/test';

const SINGLE_ESP = '78da8dcac10d80200c05d0347114af4df8b68a0ce0dd840908b4b3716107466305ee8fce5411df20898120ac168dcb03e526b75d8e6aeeba8566a741c7977f2c74f41606'
const DEVICE_CONFIG_FOR_SINGLE_ESP = '78da01660099ff012439633137383033392d313130332d346537652d613631342d6433356532663163656666340001010550756d70310000a041010c0000000001021254656d706572617475726553656e736f72310d010f54656d7053656e736f724e6f646531d20903000000eb341a42'

/*
dioxus-sdk serializes persistent storage entries via custom method using serde and zlib. See dioxus-sdk/src/storage/mod.rs::serde_to_string.
It is not feasible to reconstruct this serialization from a JSON string within the tests.
Instead, create the desired persistent storage entry in the web version of the app and copy the serialized value from the browser's local storage to the test.
Additionally add the human readable JSON string as a comment to improve readability of the test.

esps = SINGLE_ESP
"esps": {                                                                                                                                                                                                                                              
  "9c178039-1103-4e7e-a614-d35e2f1ceff4": {                                                                                                                                                                                                            
    "id": "9c178039-1103-4e7e-a614-d35e2f1ceff4",                                                                                                                                                                                                      
    "ip": "192.168.1.173",
    "name": "ESP1"
  }
}

device_configs = DEVICE_CONFIG_FOR_SINGLE_ESP
device_configs: "9c178039-1103-4e7e-a614-d35e2f1ceff4": {
  "demultiplexers": [],
  "simple_pumps": [
    {
      "id": 1,
      "name": "Pump1",
      "throughput": 20.0,
      "pin_num": 12,
      "demultiplexer_data": null,
      "preferred_notification_target_ids": [],
      "suppress_notifications": false
    }
  ],
  "simple_sensors": [],
  "ds18b20": [
    {
      "id": 2,
      "name": "TemperatureSensor1",
      "pin_num": 13,
      "nodes": [
        {
          "name": "TempSensorNode1",
          "rom_code": 1234,
          "measure_resolution": "B12"
        }
      ],
      "preferred_notification_target_ids": [],
      "suppress_notifications": false
    }
  ],
  "tds_sensors": []
  }
}

*/

test('create routine', async ({ page }) => {
  await page.addInitScript(({ espsStorageValue, deviceConfigStorageValue }) => {
    localStorage.setItem('esps', espsStorageValue);
    localStorage.setItem('edited_device_configs', deviceConfigStorageValue);
  }, { espsStorageValue: SINGLE_ESP, deviceConfigStorageValue: DEVICE_CONFIG_FOR_SINGLE_ESP });

  await page.goto('http://127.0.0.1:8080/routines/9c178039-1103-4e7e-a614-d35e2f1ceff4');
  await page.getByTestId('button-add-routine').click();
  await page.getByTestId('input-routine-name').click();
  await page.getByTestId('input-routine-name').fill('Routine1');
  await page.getByTestId('select-frequency').selectOption('Monthly');
  await page.getByTestId('input-datetime').click();
  await page.getByTestId('input-datetime').fill('2025-01-01T13:00');
  await page.getByTestId('button-add-sequential-action').click();
  await page.getByTestId('select-target-device').selectOption('1');
  await page.getByTestId('input-simple-pump-amount-action-amount').click();
  await page.getByTestId('input-simple-pump-amount-action-amount').fill('20');
  await page.getByTestId('button-routine-submit-action').click();
  await page.getByTestId('button-add-parallel-action').click();
  await page.getByTestId('select-action-type').selectOption('DS18B20NotifyTemperatureAction');
  await page.getByTestId('select-target-device').selectOption('2');
  await page.getByTestId('select-ds18b20-node').selectOption('TempSensorNode1');
  await page.getByTestId('button-routine-submit-action').click();
  await page.getByTestId('button-save-routine').click();
  await expect(page.getByTestId('table-routines')).toContainText('Routine1');
  await page.getByTestId('button-edit-routine').click();
  await expect(page.getByTestId('select-event-type')).toHaveValue('ClockEvent');
  await expect(page.getByTestId('select-frequency')).toHaveValue('Monthly');
  await expect(page.getByTestId('input-datetime')).toHaveValue('2025-01-01T13:00');
});
