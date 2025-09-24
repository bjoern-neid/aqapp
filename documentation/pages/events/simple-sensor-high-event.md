---
title: Simple Sensor High Event
---

## Overview

This event is triggered when the specified simple sensor detects the value high on its input pin.

## Prerequisites

- At least one simple sensor configured for the ESP

## Attributes

| Attribute     | Description                                                                                                                                                                                  |
| ------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Target device | The simple sensor to observe.                                                                                                                                                                |  |
| Timeout       | After the event has triggered, it will not trigger again for the specified timeout in seconds. This avoids the event triggering many times in a row as long as sensor value does not change. |