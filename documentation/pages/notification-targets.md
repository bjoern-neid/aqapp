---
title: Notification Targets
---

The AQServ sends notifications if relevant events occur.
Those include device related events as well as manual notifications via the notify action.

## Configuring Notifications

To configure notification targets for a given ESP, navigate to the `my devices` view.
Find the respective ESP and open the `notification targets`.
You can load the notification configuration stored on the ESP which will overwrite any local changes.
New targets can be added here.
The view also allows to edit or delete any existing target
Once finished with the changes, upload them to the ESP.

The following notification targets can be added:
- [Telegram](/notification-targets/telegram.md)

By default all notifications are sent to a serial target.
When connecting the ESP to a computer and observing it using `espflash monitor` they are printed to the console.
The default target can be changed in the notification targets view.
Note that the serial target can not be removed.

Like devices, notification targets must have a unique numeric id.
While you can manually set this id it is recommended to use the automatically assigned id when adding a new notification target.

## Device-Specific Notification Behavior
When configuring a [device](/devices.md) the device-specific notification behavior can be set.
The user can choose which notification targets shall be notified in case of device-specific events.
Notifications can also be disabled for the device.

## JSON Editor

The notification targets configuration is stored on the ESP using the JSON format.
It is possible to switch to a JSON text editor in the notification targets view.
The main purpose of the JSON editor is to allow configuring notification target types which are not yet available in the app.
For all other purposes it is recommended to use the graphical editor.
Please ensure to use valid attributes when using the JSON editor.
The validation from the GUI editor is not present there.