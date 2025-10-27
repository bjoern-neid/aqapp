## Covers
- View "My devices"
- View "Edit device"
- ESP connection
- ESP availability check
- ESP discovery

## Prerequisites
- At least one ESP is powered on and available in the network of the device the test is performed on
- Testing device discovery is not performed using web target

## Tests
### Connect device
1. Open the "My devices" view
2. Click "Connect to new device"
3. Click "Search for devices" and wait until the loading indicator is no longer shown
4. Observe the available ESP being shown in the list "Discovered devices"
5. Select the found ESP
6. Observe the IP address and name fields being filled automatically
7. Click "Save"
8. Observe being redirected to the WiFi setup view
9. Scan for available WiFi networks
10. Select the desired network the ESP shall connect to
11. Enter the network's password
12. Go back to the "My devices" view
13. Observe the ESP being shown in the table
14. Click "Check availability"
15. Observe the newly added ESP being shown as available
16. Power off the ESP
17. Check availability again
18. Observe the ESP being shown as unavailable

### Connect device error handling
1. Open the "Connect to new device" view
2. Enter "test" as IP address
3. Click "Save"
4. Observe an error regarding the invalid IP being displayed
5. Change the IP to "192.168.1.173"
6. Click "Save"
7. Observe no error being shown