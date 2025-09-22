---
title: Simple Pump
---

## Overview

The simple pump allows to pump an amount of liquid specified in milliliters.

## Attributes

| Attribute                      | Description                                                                                                                                             |
| ------------------------------ | ------------------------------------------------------------------------------------------------------------------------------------------------------- |
| ID                             | Unique ID of the device. No other device can have the same id on the respective ESP.                                                                    |
| Name                           | Name for the device                                                                                                                                     |
| Pin number                     | Input or I/O pin number to which the device is connected on the ESP. Alternatively a configured [demultiplexer](/devices/demultiplexer.md) can be used. |
| Throughput                     | The throughput of the pump in milliliters per second                                                                                                    |
| Preferred notification targets | Optional selection of [notification targets](/notification-targets.md) to notify regarding the device. If unset, the ESP's default target is used.      |
| Suppress notifications         | If set, no notifications regarding the device are sent                                                                                                  |