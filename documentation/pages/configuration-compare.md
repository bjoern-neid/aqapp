---
title: Configuration Comparison
sidebar_icon: git-compare
---

The configuration compare view allows to compare a configuration version active on a given ESP with the version stored in the app.
Configurations are the device configuration, notification targets and routines.

This serves two main purposes:
1. Comparing your local changes with the old version on the ESP
2. Being aware of unwanted changes of the configuration active on the ESP due to failed initialization

## Change Notifications

When opening a configuration view (device config, routines, notification targets) for a specific ESP for the first time during an app session the configuration on the ESP is compared with the version in the app.
In order for the comparison to work, the ESP must be reachable on the network.
If the configuration versions differ, a respective info banner is shown in the app.
The banner allows to navigate to the configuration compare view if desired.

Notifications are not shown if the respective configuration was recently edited during the current app session.
For the same ESP and configuration type, only one such notification is shown per app session.

The notifications are mainly intended to notify about configurations which failed to initialize on the ESP.
Should a configuration fail to initialize, the ESP resets to an empty default configuration after several attempts.
This can be observed in the compare view.

## Reacting to Different Configurations

The configuration compare view shows all changes made to the configuration version active on the ESP.
Therefore the JSON representation of the configuration is used.
The view shows all deleted lines in red, lines added via the app in green and unchanged lines in gray.

The most common reactions to different versions are to either load the version from the ESP into the app or upload the app's version to the ESP.
To do so, navigate to the respective configuration view via the button shown below the changes.
