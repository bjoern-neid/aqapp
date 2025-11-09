---
title: AQLight
---

## Overview

The AQLight is a custom LED board which can be used for the lighting of the aquarium.
It comes with four different LED groups (white, red, blue and RGB) which can be controlled independently.
The pins used by an AQLight master can not be shared with other devices.

## Attributes

| Attribute                      | Description                                                                                                                                       |
| ------------------------------ | ------------------------------------------------------------------------------------------------------------------------------------------------- |
| ID                             | Unique ID of the device. No other device can have the same id on the respective ESP.                                                              |
| Name                           | Name for the device                                                                                                                               |
| TX pin                         | I/O pin number to which the master's TX connector is connected to on the ESP                                                                      |
| RX pin                         | Input or I/O pin number to which the master's RX connector is connected to on the ESP                                                             |
| RS 485                         | (Optional) I/O pin number to which the master's RS 485 connector is connected to on the ESP                                                       |
| Preferred notification targets | Optional selection of [notification targets](/notification-targets.md) to notify regarding the device. If unset, the ESP's default target is used |
| Suppress notifications         | If set, no notifications regarding the device are sent                                                                                            |

## Using multiple AQLight masters

The AQServ only supports the usage of a single modbus consisting of the RX, TX and optional RS 485 pins.
Therefore all masters must share the same pins.
If an AQLight master is already configured in the app, the same pins will be pre-selected when adding an additional one.
If the pins of any master belonging to the same ESP are changed, they are also changed for all other masters of the ESP.

## Node Configuration

After adding an AQLight, only the master is configured.
In order to be used, at least one node must be connected to the master and configured in the app as described below:

1. Configure the master
2. In the device configuration view, navigate to the newly created master and open the node configuration
3. Enter the address of the node and give it a meaningful name. A previously unused node always has address 1.
4. Finish node configuration and upload the configuration to the ESP

### Changing the node address

The address of a node is stored on the node itself.
Therefore it is not sufficient to change the address when editing the node in the app.
A change in the edit node view shall only be made if a wrong address was previously entered when configuring the node.
To correctly change a node's address, follow the steps below:

1. Navigate to the node configuration view of the respective master
2. Navigate to change node address for the respective node
3. Enter the desired address in range [1; 200] and perform the change. Ensure no error is shown.
4. Upload the configuration with the changed address to the ESP

### Using multiple AQLight nodes with the same master

In order to use multiple nodes with the same master, they must have distinct addresses.
As each previously unused node has the address 1 it must be changed before adding another node.
To do so, follow the steps below:

1. Configure a single node for the master as described above
2. Ensure the node is physically connected to the master
3. Upload the configuration to the ESP
4. Navigate to the node configuration view of the respective master
5. Change the node address as described above

This procedure must be repeated for every node which shall be connected to the master.