---
title: AQLight Notify Input Registers Action
---

## Overview

This action notifies the selected notification targets about the current temperature and status of the selected AQLight node.

## Prerequisites

- At least one AQLight master with at least one node configured for the ESP

## Attributes

| Attribute            | Description                                                                                 |
| -------------------- | ------------------------------------------------------------------------------------------- |
| Target device        | The AQLight master to use                                                                   |
| AQLight node         | The AQLight node connected to the selected master to use                                    |
| Notification targets | The notification targets to notify. If none are selected, the ESP's default target is used. |
