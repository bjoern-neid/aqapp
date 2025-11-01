---
title: "ESP Configuration"
sidebar_icon: microchip
---

The `my devices` view allows to connect to new AQServ instances and edit existing ESP configurations.
Any saved ESP can be deleted using the view.


## Connecting to an AQServ Instance

1. Connect your ESP32 to a power supply
2. Connect the device running the app to the WiFi network `AQServ-default`. No password is required.
3. Navigate to `my devices` in the app
4. Click `connect to new device`
5. Use the server search feature to discover the ESP
Select it in the list shown after discovery
If using the web version of the app, manually enter the known IP address of the ESP
6. Check if the ESP with the given IP can be reached
7. [Optional] Select an aquarium to assign the ESP to
8. Upon saving the ESP you will be redirected to the WiFi setup
9. Scan for available networks and select your home network from the list
10. Enter the WiFi password
11. Set a strong password for the WiFi network created by the ESP. Changing its SSID is optional.
The ESP creates this network in addition to connecting to your home network to allow configuring it if it can no longer reach the home network.
Choosing a weak password for this network might allow intruders to connect to your ESP and read out your home network's WiFi password.
12. Save the WiFi configuration

Note that when connecting to the ESP via your home network, the ESP's IP address will most likely differ from the IP during initial setup via the `AQServ-default` network.

## Adapting WiFi Configuration

As described in the previous section, the ESP is connected to a WiFi network upon adding it in the app.
If you want to connect the ESP to a different network later, follow the steps below

1. Ensure the ESP is reachable in the network connected 
2. Navigate to `my devices` in the app
3. Find the respective ESP and click `WiFi setup`
4. Scan for available networks
5. Select the desired network and enter its password
6. Set up the network created by the ESP as described above
7. Save the WiFi settings

In case the password of the network the ESP is connected to has changed, connect the device running the app to the `AQServ-default` network offered by the ESP.
You can now change the WiFi configuration of the ESP as described above.

## Checking the availability of connected ESPs

Using the `check availability` feature, an attempt is made to reach each configured ESP.
After waiting for a few seconds the view shows an availability indicator next to each ESP.
