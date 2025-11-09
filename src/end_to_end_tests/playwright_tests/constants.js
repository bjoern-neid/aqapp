/** A single ESP used for tests */
export const SINGLE_ESP = '78da8dcac10d80200c05d0347114af4df8b68a0ce0dd840908b4b3716107466305ee8fce5411df20898120ac168dcb03e526b75d8e6aeeba8566a741c7977f2c74f41606'
/** Device configuration containing all available device types for the `SINGLE_ESP` */
export const DEVICE_CONFIG_SINGLE_ESP = '78da658c310e82401045675c694cc0c433d86ec2088a54865e8d062e4060501291cdeed27b148feaaaa1a2fcefbfff719d5694ecc32895446124634e58963b8a651d6d79d350c54d13038277193a4500ef0c7d0040e1e76da71e9cf3d3f49a1c435c15dc29d6a51df4c8035c7ee13f9dfb9a098453e78ba236e314015e070102712a3b771664d7637bbbdb53692cbb4b1fd0fbb56ef80116e2303c'
export const STORAGE_KEY_ROUTINES = 'edited_routines'
/** Simple routine with clock event as trigger and notify action as action. Does not require any device configuration. */
export const ROUTINES_SINGLE_ESP = '78da5dcc290e84401085e17a33663241e241603ba1e8663b04861b10a826082061b928276213247ccf3df123c86b4eb350e78a39d4ca482aaa4ad8a846c71259aec55a835f39ae4b37087fe980cdc3c9011d035d1ffef402b79079ae5af1ed34f6fe7427f0796ab40306871897'

export const STORAGE_KEY_ESPS = 'esps'
export const STORAGE_KEY_DEVICE_CONFIGS = 'edited_device_configs'

export const STORAGE_KEY_AQUARIUMS = 'aquariums'
/** Two aquariums: One assigned to `SINGLE_ESP` and one unassigned. */
export const AQUARIUMS_SINGLE_ESP = '78da8dceb111c2300c4051858e3dd2eaceb264c7ee089bc88e7c47410177d98311188792111881113014d4297ef78bb71bb95a8ea11a525442c949316921ccec0a9114df0a6d9af6f365d5eb693d13c0fb3800dc0fbd19e0390f63ae3425c719891ca3d864a89104170ee61b556b4d46f1915b2909c3e2973e99a08a0fa8c137e11c2355b769fa533cc0e34b7975caed47810f76a23e5b'
/** A single aquarium not mapped to any ESP */
export const SINGLE_UNMAPPED_AQUARIUM = '78da8dcab10d80201005d0a3740fdb4bfc82043acf4dee082616169ab08f23398a23e80816af7baef7a5e63895ca880a0e3929273570f68301c1c6d5f02b7572343db7b683e8591cd1357f84e8167a0156b41a9c'

export const DEVICE_CONFIG_SINGLE_ESP_JSON = {
  "demultiplexers": [],
  "simple_pumps": [
    {
      "id": "0",
      "name": "Pump1",
      "throughput": "20",
      "pin_num": "13",
      "demultiplexer_data": null,
      "preferred_notification_target_ids": [],
      "suppress_notifications": false
    }
  ],
  "simple_sensors": [
    {
      "id": "3",
      "name": "SimpleSensor1",
      "pin_num": "13",
      "preferred_notification_target_ids": [],
      "suppress_notifications": false
    }
  ],
  "ds18b20": [
    {
      "id": "1",
      "name": "TemperatureSensor1",
      "pin_num": "14",
      "nodes": [
        {
          "name": "TempSensorNode1",
          "rom_code": "0",
          "measure_resolution": "B12"
        }
      ],
      "preferred_notification_target_ids": [],
      "suppress_notifications": false
    }
  ],
  "tds_sensors": [
    {
      "id": "4",
      "name": "TdsSensor1",
      "pin_num": "13",
      "calibration_value": "1.0",
      "attenuation": "DB11",
      "calibration": "None",
      "resolution": "R12",
      "temperature_sensor_id": "1",
      "temperature_sensor_node_name": "TempSensorNode1",
      "static_temperature": null,
      "preferred_notification_target_ids": [],
      "suppress_notifications": false
    }
  ],
  "aqlight": [
    {
      "id": "2",
      "name": "AQLightMaster1",
      "tx": "14",
      "rx": "13",
      "rs_485": null,
      "nodes": [
        {
          "name": "Node1",
          "address": "1"
        }
      ],
      "preferred_notification_target_ids": [],
      "suppress_notifications": false
    }
  ]
}

/*
dioxus-sdk serializes persistent storage entries via a custom method using serde and zlib. See dioxus-sdk/src/storage/mod.rs::serde_to_string.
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

device_configs = DEVICE_CONFIG_SINGLE_ESP
device_configs: {                                                                                                                                                                         
  "9c178039-1103-4e7e-a614-d35e2f1ceff4": {
    "demultiplexers": [],
    "simple_pumps": [
      {
        "id": 0,
        "name": "Pump1",
        "throughput": 20.0,
        "pin_num": 13,
        "demultiplexer_data": null,
        "preferred_notification_target_ids": [],
        "suppress_notifications": false
      }
    ],
    "simple_sensors": [
      {
        "id": 3,
        "name": "SimpleSensor1",
        "pin_num": 13,
        "preferred_notification_target_ids": [],
        "suppress_notifications": false
      }
    ],
    "ds18b20": [
      {
        "id": 1,
        "name": "TemperatureSensor1",
        "pin_num": 14,
        "nodes": [
          {
            "name": "TempSensorNode1",
            "rom_code": 0,
            "measure_resolution": "B12"
          }
        ],
        "preferred_notification_target_ids": [],
        "suppress_notifications": false
      }
    ],
    "tds_sensors": [
      {
        "id": 4,
        "name": "TdsSensor1",
        "pin_num": 13,
        "calibration_value": 1.0,
        "attenuation": "DB11",
        "calibration": "None",
        "resolution": "R12",
        "temperature_sensor_id": 1,
        "temperature_sensor_node_name": "TempSensorNode1",
        "static_temperature": null,
        "preferred_notification_target_ids": [],
        "suppress_notifications": false
      }
    ],
    "aqlight": [
      {
        "id": 2,
        "name": "AQLightMaster1",
        "tx": 14,
        "rx": 13,
        "rs_485": null,
        "nodes": [
          {
            "name": "Node1",
            "address": 1
          }
        ],
        "preferred_notification_target_ids": [],
        "suppress_notifications": false
      }
    ]
  }
}

aquariums = AQUARIUMS_SINGLE_ESP
"aquariums": {
  "3ce965ce-16a1-498a-8ab1-930b114b2fb1": {
    "id": "3ce965ce-16a1-498a-8ab1-930b114b2fb1",
    "name": "Aquarium1",
    "volume_liters": 120.0,
    "floor_height_cm": 5.0,
    "min_temp_c": 20.0,
    "max_temp_c": 26.0,
    "esps": [
      "9c178039-1103-4e7e-a614-d35e2f1ceff4"
    ]
  },
  "4263fbb8-5d2d-4ee4-a425-a52f439661c0": {
    "id": "4263fbb8-5d2d-4ee4-a425-a52f439661c0",
    "name": "Aquarium2",
    "volume_liters": 100.0,
    "floor_height_cm": 7.0,
    "min_temp_c": 18.0,
    "max_temp_c": 26.0,
    "esps": []
  }
}

aquariums = SINGLE_UNMAPPED_AQUARIUM
"aquariums": {                                                                                                                                                                                                                       
  "3ce965ce-16a1-498a-8ab1-930b114b2fb1": {                                                                                                                                                                                          
    "id": "3ce965ce-16a1-498a-8ab1-930b114b2fb1",                                                                                                                                                                                    
    "name": "Aquarium1",
    "volume_liters": 120.0,
    "floor_height_cm": 5.0,
    "min_temp_c": 20.0,
    "max_temp_c": 26.0,
    "esps": []
  }
}

routines = ROUTINES_SINGLE_ESP
routines = {
  "9c178039-1103-4e7e-a614-d35e2f1ceff4": [
    {
      "name": "Routine1",
      "event": {
        "event_type": "ClockEvent",
        "event": null,
        "event_2": null,
        "event_target_id": null,
        "event_timeout": 0,
        "clock_event_year": 2025,
        "clock_event_month": 1,
        "clock_event_day": 1,
        "clock_event_hour": 12,
        "clock_event_minute": 0,
        "clock_event_second": 0,
        "clock_event_frequency": "Daily",
        "ds18b20_temperature_event_node_name": null,
        "ds18b20_temperature_event_operator": null,
        "ds18b20_temperature_event_temperature_threshold": null,
        "tds_sensor_value_event_operator": null,
        "tds_sensor_value_event_tds_threshold": null
      },
      "actions": [
        [
          {
            "action_type": "NotifyAction",
            "action_target_id": null,
            "simple_pump_amount_action_amount": null,
            "simple_pump_until_event_action_event": null,
            "ds18b20_notify_temperature_action_node_name": null,
            "tds_sensor_calibration_action_electrical_conductivity": null,
            "aqlight_action_node_address": null,
            "aqlight_set_node_address_action_new_address": null,
            "aqlight_action_led_group": null,
            "aqlight_set_mode_action_mode": null,
            "aqlight_set_duty_action_white_duty": null,
            "aqlight_set_duty_action_blue_duty": null,
            "aqlight_set_duty_action_red_duty": null,
            "aqlight_set_duty_action_rgb_red_duty": null,
            "aqlight_set_duty_action_rgb_green_duty": null,
            "aqlight_set_duty_action_rgb_blue_duty": null,
            "notification_target_ids": [],
            "notify_action_message": "Message from routine",
            "notify_action_severity_level": "Info",
            "notify_action_source": "Routine1"
          }
        ]
      ],
      "error_notification_target_ids": []
    }
  ]
}

*/