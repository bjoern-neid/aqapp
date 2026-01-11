---
title: AQLight Set Mode Action
---

## Overview

This action turns the specified LED group(s) on or off for the selected AQLight node.

## Prerequisites

- At least one AQLight master with at least one node configured for the ESP

## Attributes

| Attribute     | Description                                                                             |
| ------------- | --------------------------------------------------------------------------------------- |
| Target device | The AQLight master to use                                                               |
| AQLight node  | The AQLight node connected to the selected master to use                                |
| LED group     | The LED group(s) which be turned on or off. Can be any of [White, Red, Blue, RGB, All]. |
| Mode          | The new mode for the LED group(s) (on or off)                                           |
