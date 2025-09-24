---
title: DS18B20 Temperature Event
---

## Overview

This event is triggered when the temperature measured by the given DS18B20 is above or below a specified threshold.

## Prerequisites

- At least one DS18B20 master with at least one node configured for the ESP

## Attributes

| Attribute             | Description                                                                                                                                                                                                       |
| --------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Target device         | The DS18B20 master to use for the observe                                                                                                                                                                         |
| DS18B20 node          | The node of the selected master to use                                                                                                                                                                            |
| Event operator        | Operator for the threshold check. Can be less than or greater than                                                                                                                                                |
| Temperature threshold | The target temperature above or below the event triggers                                                                                                                                                          |
| Timeout               | After the event has triggered, it will not trigger again for the specified timeout in seconds. This avoids the event triggering many times in a row as long as the temperature stays above / below the threshold. |