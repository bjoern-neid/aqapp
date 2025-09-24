---
title: Actions
sidebar_icon: check
---

Actions are used to perform steps by a device connected to the ESP or the ESP itself.
A single action can be triggered using the `actions` view.
A routine used to automate the aquarium can contain an arbitrary amount of actions.

## Running a Single Action

1. Navigate to `actions`
2. Select the ESP on which to run the action
3. Select the desired action type
4. Specify all attributes required. See the section for the respective action type for details.
5. Run the action

In case validation errors occur check that valid values are provided for all attributes.
Note that an action can only be run if the ESP has a compatible configuration, i.e. has devices of the required types configured.