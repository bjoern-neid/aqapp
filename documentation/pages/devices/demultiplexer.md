---
title: Demultiplexer
---

## Overview

A demultiplexer allows to save pins on the ESP by connecting actuators to the demultiplexer instead of directly to a pin.
The connection of sensors via a demultiplexer is not possible.
The pins used by a demultiplexer can not be shared with other devices.

## Attributes

| Attribute   | Description                                                                                      |
| ----------- | ------------------------------------------------------------------------------------------------ |
| ID          | Unique ID of the device. No other device can have the same id on the respective ESP.             |
| Name        | Name for the device                                                                              |
| Enable pin  | Optional I/O pin number which controls the demultiplexer's enabled state                         |
| Signal pin  | I/O pin which is used to propagate a signal to a connected device                                |
| Select pins | At least two I/O pins which are used to select one of the devices connected to the demultiplexer |