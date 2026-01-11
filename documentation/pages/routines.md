---
title: Routines
sidebar_icon: workflow
---

Routines allow to automatically run a set of actions when a trigger [event](/events.md) occurs.
This allows to run actions in fixed time intervals or after device-specific triggers.
Example usages include automating the adding of fertilizer or sending periodic notifications about the water temperature and quality.

The routines view allows to add new routines for an ESP, modify existing ones and delete them if necessary.

## Creating a New Routine

1. Navigate to `my devices`
2. Find the respective ESP and open the `routines` view
3. [Optional] Load the routine configuration currently stored on the ESP. Note that this will delete any local changes made to this ESP's routines.
4. Add a new routine
5. Give the routine a unique name
6. Configure an [event](/events.md) used to trigger the routine. Note that some events can only be added using the JSON editor.
7. Add [actions](/actions.md) that shall run when the routine is triggered
8. Save the routine

## Synchronization With the ESP

Changes made to the routines of an ESP in the app are not immediately uploaded to the ESP.
After finishing your changes, click the upload button in the routines view.
If the upload fails make sure that the ESP is reachable and no errors are shown for the configuration.

Local changes to the routines can be discarded by loading the version present on the ESP.

## Behavior of Routine Actions

Routines support to run the actions one after another or in parallel.
When configuring a routine, the first action added must be a sequential action.
Each sequential action in a routine creates a parallel actions container.
This is rendered with a dotted red border.
Additional actions can be added to this container.

When adding a new sequential action, an additional parallel actions container is created.
All parallel action containers are run one after another.
The actions inside such a container run in parallel.
The sequentially running containers can be re-arranged using drag and drop.
Note that this feature may be unavailable depending on the used platform.
See the examples below for the different behavior of contained actions:

### Example: Routine With All Actions Running Sequentially

When adding only sequential actions to a routine there will be as many parallel action containers as there are actions.
Each of the containers only includes a single action.
As the parallel action containers are processed one after another, all the actions run sequentially.

### Example: Mixing Sequential and Parallel Actions

![Mixed sequential and parallel actions of a routine](/public/routine-actions-mixed.png)

In the given example the two simple pump amount actions are run one after another.
Afterwards a parallel action container with two notify actions follows.
Those are executed in parallel after the second simple pump amount action is finished.

## Avoiding Performance Issues

The ESP32 has limited RAM.
To avoid too many routine threads taking up space it is recommended to limit the number of routines configured for a single ESP.
There should not be multiple routines with the same trigger events.
Instead, create a single routine with the desired trigger and add all the desired actions.

## JSON Editor

Routines are stored on the ESP using the JSON format.
It is possible to switch to a JSON text editor in the routines view.
This is only recommended for advanced users.
Please ensure to use valid attributes when using the editor.
E.g. the existence of provided device ids is not validated here.

Instead of editing the whole routine in the JSON editor, the routine's trigger event can be edited as JSON separately.
This is useful as event types including event chaining (and, or, not) can not be configured using the graphical editor.
Note that only the required attributes of the event must be set using the JSON editor.
See [events](/events.md) for the required attributes for each event type.
All other attributes must remain at their default value (usually null).