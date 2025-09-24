---
title: Not Event
---

## Overview

This event is used to chain negate another event.
If the specified event is not triggered, the not event triggers.

## Prerequisites

- This event can not be configured using the graphical editor. The JSON editor must be used.

## Attributes

| Attribute | Description         |
| --------- | ------------------- |
| Event     | The event to negate |

All additional attributes shown in the JSON editor must remain at their default value (usually null).

## Example JSON

```json
{
  "event_type": "NotEvent",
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
  "event_2": null,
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