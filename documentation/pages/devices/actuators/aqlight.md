---
title: AQLight
---

## Overview

The AQLight is a custom LED board which can be used for the lighting of the aquarium.
It comes with four different LED groups (white, red, blue and RGB) which can be controlled independently.

## Attributes

| Attribute                      | Description                                                                                                                                       |
| ------------------------------ | ------------------------------------------------------------------------------------------------------------------------------------------------- |
| ID                             | Unique ID of the device. No other device can have the same id on the respective ESP.                                                              |
| Name                           | Name for the device                                                                                                                               |
| TX pin                         | TODO                                                                                                                                              |
| RX pin                         | TODO                                                                                                                                              |
| RS 485                         | TODO                                                                                                                                              |
| Preferred notification targets | Optional selection of [notification targets](/notification-targets.md) to notify regarding the device. If unset, the ESP's default target is used |
| Suppress notifications         | If set, no notifications regarding the device are sent                                                                                            |

## Node Configuration

After adding an AQLight, only the master is configured.
In order to be used, at least one node must be connected to the master and configured in the app as described below:

1. Configure the master
2. In the device configuration view, navigate to the newly created master and open the node configuration
3. Enter the address of the node and give it a meaningful name. A previously unused node always has address 1.
4. Finish node configuration and upload the configuration to the ESP

### Change node address

In order to use multiple nodes with the same master, they must have distinct addresses.
As each previously unused node has the address 1 it must be changed before adding another node.
To do so, follow the steps below:

1. Configure a single node for the master as described above
2. Ensure the node is physically connected to the master
3. Upload the configuration to the ESP
4. Navigate to the node configuration view of the respective master
5. Navigate to change node address for the newly added node
6. Enter the desired address in range [1; 200] and perform the change. Ensure no error is shown.
7. Upload the configuration with the changed address to the ESP

This procedure must be repeated for every node which shall be connected to the master.