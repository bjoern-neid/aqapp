---
title: Notify Action
---

## Overview

This action sends a custom notification to the specified notification targets.
It can for example be used in a routine to get updates about the water temperature.


## Prerequisites

None

## Attributes

| Attribute            | Description                                                                                  |
| -------------------- | -------------------------------------------------------------------------------------------- |
| Message              | The message to send                                                                          |
| Severity level       | The severity level to show as part of the message. Can be any of [info, warning]             |
| Source               | A text shown as part of the notification to identify its source. Can e.g. be a routine name. |
| Notification targets | The notification targets to notify. If none are selected, the ESP's default target is used.  |

## Example

An example notification with the following parameters

| Attribute      | Value        |
| -------------- | ------------ |
| Message        | test message |
| Severity level | Info         |
| Source         | routine 1    |

is shown as

```
INFO (from routine 1)
test message
```