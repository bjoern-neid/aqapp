---
title: "Quick Start Guide"
sidebar_icon: power
---

## Connecting to an AQServ Instance

1. Connect your ESP32 to a power supply
2. Connect the device running the app to the WiFi network `AQServ-default`. No password is required.
3. Navigate to `my devices` in the app
4. Click `connect to new device`
5. Use the server search feature to discover the ESP
Select it in the list shown after discovery
If using the web version of the app, manually enter the known IP address of the ESP
6. Check if the ESP with the given IP can be reached
7. Upon saving the ESP you will be redirected to the WiFi setup
8. Scan for available networks and select your home network from the list.
If scanning fails the device running the app likely did not connect to the `AQServ-default` network again after scanning was finished.
In this case manually enter the SSID of your home network instead of selecting it from the list.
9.  Enter the WiFi password
10. Set a strong password for the WiFi network created by the ESP.
The ESP creates this network in addition to connecting to your home network to allow configuring it if it can no longer reach the home network.
Choosing a weak password for this network might allow intruders to connect to your ESP and read out your home network WiFi password.
1.  Save the WiFi settings
2.  When connecting to the ESP via your home network, the ESP's IP address will most likely differ from the IP during initial setup via the `AQServ-default` network.
Connect the device running the app to the home network for which the ESP was configured. Change the IP address of the ESP in the app if necessary.
The IP address can be found in your router's web interface which lists all devices connected to the network.

## Configuring a Pump Connected to the ESP

The configuration of devices is specific to the device type you want to connect.
See the section [devices](/devices.md) for more details.
All examples below use a single simple pump.

1. Navigate to `device configuration` in the app
2. Select the ESP connected in the previous step
3. Add a new simple pump
4. Choose an ID and name for the pump
5. Select the GPIO pin number to which the pump is connected on the ESP32
6. Set the throughput of the pump in milliliters and save the pump
7. Upload the updated device configuration to the ESP

## Running an Action

1. Navigate to `actions` in the app
2. Select the connected ESP
3. Select the simple pump amount action
4. Select the pump configured in the previous step
5. Choose an amount to pump in milliliters and run the action
6. Observe the pump pumping

## Creating an Automation Routine

1. Navigate to `my devices` in the app
2. Click `routines` next to the configured ESP
3. Add a new routine
4. Choose a name for the routine
5. Choose a clock [event](/events.md) as trigger to run the routine after a fixed time interval
6. Choose a first trigger time a few minutes ahead of the current time
7. Add a sequential action
8. Configure a simple pump amount action as described in the previous step
9. Save the routine
10. Upload the updated routine config to the ESP
11. Observe the pump starting to pump at the chosen first trigger time
