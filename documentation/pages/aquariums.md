---
title: Aquariums
sidebar_icon: waves
---

The app allows to configure aquariums with basic attributes like volume and temperature thresholds.
This allows to show hints for the parameters when configuring related actions like the [notify temperature action](/actions/ds18b20-notify-temperature-action.md) or the [simple pump amount action](/actions/simple-pump-amount-action.md).
Configuring aquariums is completely optional.
All routine and action features can be used with only configuring respective ESP instances.

The aquariums view is used to create new aquarium instances, edit existing ones or delete them.

## Creating an Aquarium

1. Navigate to `aquariums`
2. Create a new aquarium
3. Give it a name and enter all parameters fitting for the aquarium
4. Assign ESPs used for the aquarium
5. Save the new aquarium instance

## ESP to Aquarium Mapping

Each ESP can optionally be assigned to a single aquarium.
This allows aquarium attributes like volume or temperature constraints to be shown as a hint when configuring related actions.
Mapping to an aquarium can be done while connecting a new ESP or editing an existing one.
When editing a aquarium ESPs currently not assigned to any aquarium can also be added.
To assign an ESP to another aquarium, it must first be removed from the currently used one.
