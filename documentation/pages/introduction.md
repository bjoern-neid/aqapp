---
title: Introduction
sidebar_icon: book-check
---

This is the documentation for the AQApp which is part of the AQProject.
The AQProject is an automation project for aquariums and other artificial environments.
The AQApp provides a user interface to configure and interact with the `AQServ` applications running on an ESP32.
It is the recommended way to configure an aquarium automation project using the AQServ.

## Features

- Connect to and manage one or multiple AQServ instances
- Configure the devices (sensors and actuators) connected to an ESP32
- Trigger actions for the connected devices, e.g. measure temperature, pump water
- Configure routines to automatically run actions when a trigger event occurs
- Configure notifications via Telegram

To edit this page, open the `pages/introduction.mdx` file.

## Getting Started

If you do not yet have an ESP32 with AQServ flashed, follow the instructions here: [AQServ Repository](https://gitlab.oth-regensburg.de/trj31700/aqserv.git)

### Installation

To install the app, download the version matching your operating system from [AQApp Releases](https://gitlab.oth-regensburg.de/trj31700/aqapp/-/releases).
Copy the contents of the release to an installation location of your choice.
The app can be started by running the executable file in the release files.

#### Compiling From Source

If you wish to manually build the app or no pre-compiled binary exists for your operating system, you can build the app from the sources.

1. Clone the app's GIT repository
    ```
    git clone https://gitlab.oth-regensburg.de/trj31700/aqserv
    ```
2. Follow the instructions in the `README.md` file
3. Build the app
    ```
    dx bundle --platform desktop
    ```
4. Find the build output in `[path-to-cloned-repository]\target\dx\a-qtest\release\[your-os]\app`
5. Copy the contents of the directory to the installation location of your choice
6. Launch the app using the executable file