---
title: Clock Event
---

## Overview

This event is triggered each time a fixed time interval has elapsed.

## Prerequisites

None

## Attributes

| Attribute      | Description                                                                                                                                      |
| -------------- | ------------------------------------------------------------------------------------------------------------------------------------------------ |
| Frequency type | The frequency how often the event shall trigger. Can be any of [hourly, daily, weekly, monthly, yearly, custom value in seconds]                 |
| Frequency [s]  | [Only if the custom frequency type is used] The frequency in seconds how often the event shall trigger                                           |
| First trigger  | Date and time at which the event shall first be triggered. From this point onwards, the event triggers every time the set frequency has elapsed. |