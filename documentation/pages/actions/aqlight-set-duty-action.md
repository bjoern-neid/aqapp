---
title: AQLight Set Duty Action
---

## Overview

This action sets the color for the specified LED group(s) on the selected AQLight node.

## Prerequisites

- At least one AQLight master with at least one node configured for the ESP

## Attributes

| Attribute     | Description                                                                                  |
| ------------- | -------------------------------------------------------------------------------------------- |
| Target device | The AQLight master to use                                                                    |
| AQLight node  | The AQLight node connected to the selected master to use                                     |
| LED group     | The LED group(s) which shall change their color. Can be any of [White, Red, Blue, RGB, All]. |

Depending on the selected LED group(s) one or multiple inputs for the respective color channel is shown.
For all single color LED groups (white, red, blue) a slider is shown which allows to select the duty in range [0; 255].
For the RGB LEDs a color picker can be used to select the desired color.
