---
title: Devices
sidebar_icon: monitor-cog
---

This section gives an overview on how to configure the supported device types in the app.
Note that each device needs to be assigned a unique numeric id.
While the id can be manually changed, it is recommended to use the automatically assigned id when adding a new device.

## Connecting the Device to the ESP
Ensure to connect the device to a compatible GPIO pin or [demultiplexer](/devices/demultiplexer.md).
When configuring a device in the app, only the compatible connection options are shown.

### Actuators

Actuators can be directly connected to a GPIO pin of the ESP.
Some actuators can additionally be connected to a [demultiplexer](/devices/demultiplexer.md).
Please check the documentation for the respective device type to find details on how to connect the device.

### Sensors

Sensors must be connected to a GPIO pin of the ESP.
The usage of a [demultiplexer](/devices/demultiplexer.md) is not possible.

## Adding a New Device

1. Navigate to `device configuration` in the app
2. Select the ESP whose devices shall be configured
3. [Optional] Load the configuration currently stored on the ESP.
Note that this will delete any local changes which have not yet been uploaded.
4. Click the add button associated with the respective device type
5. Enter all attributes necessary for the respective device.
See the device-specific sections for more details
6. Save the new device

## Editing Existing Devices

The device configuration view allows editing and deleting the existing devices.
While editing, the same options as when adding a new device are available.

## Synchronization With the ESP

Changes made to the device config in the app are not immediately uploaded to the ESP.
After finishing your changes, click the upload button in the device configuration view.
If the upload fails make sure that the ESP is reachable and no errors are shown for the configuration.

Local changes to the device configuration can be discarded by loading the version present on the ESP.

## JSON Editor

The device configuration is stored on the ESP using the JSON format.
It is possible to switch to a JSON text editor in the device configuration view.
The main purpose of the JSON editor is to allow configuring device types which are not yet available in the app.
For all other purposes it is recommended to use the graphical editor.
Please ensure to use valid attributes when using the JSON editor.
E.g. the existence of provided device ids is not validated here.