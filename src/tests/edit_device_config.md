## Covers
- View "Device configuration"
- View "Edit simple pump"
- View "Edit DS18B20 master"
- View "Edit DS18B20 node"
- View "Edit demultiplexer"

## Prerequisites
- At least one ESP is powered on and available in the network of the device the test is performed on. The ESP has been added in the app. It currently has no devices configured.

## Tests
### Reloading configuration from ESP
1. Open the "Device configuration" view
2. Choose an available ESP from the select
3. Click "Load config from ESP"
4. Add a simple pump with any required parameters
5. Observe the new pump being shown
6. Reload the config from the ESP
7. Observe the config currently stored on the ESP being restored. The new pump is no longer present

### Uploading configuration to ESP
1. Open the "Device configuration" view
2. Choose an available ESP from the select
3. Click "Load config from ESP"
4. Add a simple pump with id = 0, name = Pump1, pin number = GPIO0, throughput = 20
5. Add a demultiplexer with id = 1, name = Demux1, no enable pin, signal pin = GPIO1, select pins = GPIO2, GPIO3
6. Observe all added devices being shown in the view
7. Add a simple pump with id = 2, name = Pump2, pin number = GPIO4, throughput = 20
8. Remove the simple pump with id 2
9. Observe it no longer being shown in the view.
10. Click "Upload config to ESP"
11. Observe no error being shown
12. Reload the config from the ESP
13. Observe the newly set config being shown

### Device config validation
1. Open the "Device configuration" view
2. Choose an available ESP from the select
3. Click "Load config from ESP"
4. Add a simple pump with id = 0, name = Pump1, pin number = GPIO0, throughput = 20
5. Attempt to add a demultiplexer with id = 0, name = Demux1, no enable pin, signal pin = GPIO1, select pins = GPIO2, GPIO3
6. Observe an error being shown that device ids must be unique
7. Add a demultiplexer with id = 1, name = Demux1, no enable pin, signal pin = GPIO1, select pins = GPIO2, GPIO3
8. Set this demultiplexer to be used by simple pump with id = 0
9. Delete the demultiplexer with id = 1
10. Attempt to upload the device config
11. Observe an error being shown that the demultiplexer set for the pump no longer exists

### Configuring a temperature sensor - TODO
1. Add a DS18B20 master with id = 1, name = Temp1, pin number = GPIO1
2. Edit the nodes of the DS18B20 master. Add a node with name = Node1, rom code = 1, measure resolution = 2 decimal places.