---
title: DS18B20 Notify Temperature Action
---

## Overview

This action measures the temperature using the selected DS18B20 and sends a notification with the temperature value to the selected notification targets.

## Prerequisites

- At least one DS18B20 master with at least one node configured for the ESP

## Attributes

| Attribute            | Description                                                                                 |
| -------------------- | ------------------------------------------------------------------------------------------- |
| Target device        | The DS18B20 master to use                                                                   |
| DS18B20 node         | The DS18B20 node connected to the selected master to use for the measurement                |
| Notification targets | The notification targets to notify. If none are selected, the ESP's default target is used. |