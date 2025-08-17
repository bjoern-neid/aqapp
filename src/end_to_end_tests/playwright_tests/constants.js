export const SINGLE_ESP = '78da8dcac10d80200c05d0347114af4df8b68a0ce0dd840908b4b3716107466305ee8fce5411df20898120ac168dcb03e526b75d8e6aeeba8566a741c7977f2c74f41606'
export const DEVICE_CONFIG_FOR_SINGLE_ESP = '78da01660099ff012439633137383033392d313130332d346537652d613631342d6433356532663163656666340001010550756d70310000a041010c0000000001021254656d706572617475726553656e736f72310d010f54656d7053656e736f724e6f646531d20903000000eb341a42'

export const STORAGE_KEY_ESPS = 'esps'
export const STORAGE_KEY_DEVICE_CONFIGS = 'edited_device_configs'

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