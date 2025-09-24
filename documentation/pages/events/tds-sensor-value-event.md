---
title: TDS Sensor Value Event
---

## Overview

This event is triggered when the specified TDS sensor measures a TDS value above or below a specified threshold.

## Prerequisites

- At least one TDS sensor configured for the ESP

## Attributes

| Attribute      | Description                                                                                                                                                                                                     |
| -------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Target device  | The TDS sensor to observe                                                                                                                                                                                       |
| Event operator | Operator for the threshold check. Can be less than or greater than                                                                                                                                              |
| TDS threshold  | The target TDS value in parts per million above or below the event triggers                                                                                                                                     |
| Timeout        | After the event has triggered, it will not trigger again for the specified timeout in seconds. This avoids the event triggering many times in a row as long as the TDS value stays above / below the threshold. |