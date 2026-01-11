## Covers
- View "My devices"
- View "Edit device"
- ESP connection
- ESP availability check
- ESP discovery
- ESP WiFi setup

## Prerequisites
- At least one ESP is powered on
- A WiFi network under control of the tester is available
- Testing device discovery is not performed using the web target

## Tests
### WiFi setup
1. Open the "My devices" view
2. Connect the device which the test is performed on to the network created by the ESP, usually with SSID `AQServ-default`
3. Click "Connect to new device"
4. Click "Search for devices" and wait until the loading indicator is no longer shown
5. Observe the available ESP being shown in the list "Discovered devices"
6. Select the found ESP
7. Observe the IP address and name fields being filled automatically
8. Click "Save"
9. Observe being redirected to the WiFi setup view
10. Scan for available WiFi networks
11. Select the desired network the ESP shall connect to
12. Enter the network's password
13. For the WiFi network created by the ESP, keep the SSID unchanged and choose a password of your choice
14. Save the WiFi settings
15. Connect the machine on which the test is performed to the configured home network
16. Find the IP address of the ESP in the home network using the router's web interface
17. Go back to the "My devices" view
18. Observe the ESP being shown in the table
19. Change the IP address of the ESP to the one in your home network
20. Click "Check availability" in the "My devices" view
21. Observe the newly added ESP being shown as available
22. Observe the `AQServ-default` WiFi network still being available on the test machine
23. Power off the ESP
24. Check availability again
25. Observe the ESP being shown as unavailable