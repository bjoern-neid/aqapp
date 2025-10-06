---
title: TDS Sensor
---

## Overview

The TDS sensor measures the water quality in parts per million.

## Attributes

| Attribute                      | Description                                                                                                                                       |
| ------------------------------ | ------------------------------------------------------------------------------------------------------------------------------------------------- |
| ID                             | Unique ID of the device. No other device can have the same id on the respective ESP.                                                              |
| Name                           | Name for the device                                                                                                                               |
| Pin number                     | Analog I/O pin number to which the device is connected on the ESP                                                                                 |
| Attenuation                    | Attenuation value used if the voltage the TDS sensor applies is outside the range of ADC used by the ESP                                          |
| Resolution                     | Accuracy of the measured value in bits                                                                                                            |
| Temperature sensor             | DS18B20 master used to measure the water temperature for the calculation of the result value                                                      |
| DS18B20 node                   | DS18B20 node used to measure the water temperature for the calculation of the result value                                                        |
| Static temperature             | If no temperature sensor is available, a static temperature in degrees celsius can be used for the calculation of the result value.               |
| ADC calibration                | Specify if the analog digital converter used by the ESP uses line calibration. In doubt leave at `None`.                                          |
| Calibration value              | Value that is multiplied with the measured TDS value. Can be manually set or calculated using the TDS sensor calibration action                   |
| Preferred notification targets | Optional selection of [notification targets](/notification-targets.md) to notify regarding the device. If unset, the ESP's default target is used |
| Suppress notifications         | If set, no notifications regarding the device are sent                                                                                            |

## Calibration

The TDS sensor needs to be calibrated using a calibration solution.
If the calibration value is already known it can be defined while configuring the device.

To manually calibrate the sensor, follow these steps:
1. Configure the TDS sensor without providing a calibration value
2. Upload the new device configuration to the ESP
3. Open the device configuration view and navigate to the new TDS sensor
4. Open the calibration view
5. Place the TDS sensor in the solution
6. Enter the value for the electrical conductivity or the TDS value which can be found on the bottle of the calibration solution and click `calibrate`
7. Upload the updated device configuration to the ESP