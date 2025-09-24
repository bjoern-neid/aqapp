---
title: Or Event
---

## Overview

This event is used to chain two arbitrary other events using an OR operator.
If at least one of the chained events is triggered, the or event is triggered.

## Prerequisites

- This event can not be configured using the graphical editor. The JSON editor must be used.

## Attributes

| Attribute | Description               |
| --------- | ------------------------- |
| Event     | The first event to chain  |
| Event 2   | The second event to chain |

All additional attributes shown in the JSON editor must remain at their default value (usually null).

## Example JSON

Recommended method to create the JSON representation for the two chained events:
1. Select the desired event type in the graphical editor and configure it
2. Switch to the JSON event editor
3. Copy the JSON string and switch to the graphical editor
4. Switch the event type to and event
5. Paste the copied JSON string as `event` or `event_2`

```json
{
  "event_type": "OrEvent",
  "event": {
    "event_type": "SimpleSensorHighEvent",
    "event": null,
    "event_2": null,
    "event_target_id": 4,
    "event_timeout": 120,
    "clock_event_year": null,
    "clock_event_month": null,
    "clock_event_day": null,
    "clock_event_hour": null,
    "clock_event_minute": null,
    "clock_event_second": null,
    "clock_event_frequency": null,
    "ds18b20_temperature_event_node_name": null,
    "ds18b20_temperature_event_operator": null,
    "ds18b20_temperature_event_temperature_threshold": null,
    "tds_sensor_value_event_operator": null,
    "tds_sensor_value_event_tds_threshold": null
  },
  "event_2": {
    "event_type": "DS18B20TemperatureEvent",
    "event": null,
    "event_2": null,
    "event_target_id": 2,
    "event_timeout": 180,
    "clock_event_year": null,
    "clock_event_month": null,
    "clock_event_day": null,
    "clock_event_hour": null,
    "clock_event_minute": null,
    "clock_event_second": null,
    "clock_event_frequency": null,
    "ds18b20_temperature_event_node_name": "Node1",
    "ds18b20_temperature_event_operator": "LessThan",
    "ds18b20_temperature_event_temperature_threshold": 20,
    "tds_sensor_value_event_operator": null,
    "tds_sensor_value_event_tds_threshold": null
  },
  "event_target_id": null,
  "event_timeout": 0,
  "clock_event_year": null,
  "clock_event_month": null,
  "clock_event_day": null,
  "clock_event_hour": null,
  "clock_event_minute": null,
  "clock_event_second": null,
  "clock_event_frequency": null,
  "ds18b20_temperature_event_node_name": null,
  "ds18b20_temperature_event_operator": null,
  "ds18b20_temperature_event_temperature_threshold": null,
  "tds_sensor_value_event_operator": null,
  "tds_sensor_value_event_tds_threshold": null
}
```