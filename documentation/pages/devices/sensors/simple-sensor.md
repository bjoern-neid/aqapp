---
title: Simple Sensor
---

## Overview

The simple sensor device type can be used for any sensor which only provide a binary high/low signal.
An example for this is a leak sensor.

## Attributes

| Attribute                      | Description                                                                                                                                       |
| ------------------------------ | ------------------------------------------------------------------------------------------------------------------------------------------------- |
| ID                             | Unique ID of the device. No other device can have the same id on the respective ESP.                                                              |
| Name                           | Name for the device                                                                                                                               |
| Pin number                     | I/O pin number to which the device is connected on the ESP                                                                                        |
| Preferred notification targets | Optional selection of [notification targets](/notification-targets.md) to notify regarding the device. If unset, the ESP's default target is used |
| Suppress notifications         | If set, no notifications regarding the device are sent                                                                                            |