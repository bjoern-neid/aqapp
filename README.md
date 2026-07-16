# AQapp

This is an application for controlling and configuring an automated aquarium. The app is written in Rust, using [Dioxus](https://dioxuslabs.com/).

The app can currently be compiled for and run on Windows, Linux and WASM.
Support for Android is planned once the Dioxus SDK storage module (see [Dioxus SDK](https://github.com/DioxusLabs/sdk)) supports persistency on Android.

## 📌 Getting Started
A step-by-step guide on installing the necessary dependencies for the project. 

👉 Find current information and alternative installation paths on the official website: [Dioxus Setup](https://dioxuslabs.com/learn/0.6/guide/tooling#)

## ⚙️ System Dependencies
- [Linux](#linux)
- [Windows](#windows)

---

## Linux
Here are the required dependencies for some popular distributions:

```sh
sudo apt update
sudo apt install libwebkit2gtk-4.1-dev \
  build-essential \
  curl \
  wget \
  file \
  libxdo-dev \
  libssl-dev \
  libayatana-appindicator3-dev \
  librsvg2-dev
```

👉 Next: [Install Rust](#install-rust)

---

## Windows
### 🔧 Install Microsoft C++ Build Tools
1. Download [Microsoft C++ Build Tools](https://visualstudio.microsoft.com/de/visual-cpp-build-tools/).
2. During installation, select the **“Desktop development with C++”** option.

### Install Npcap
In order to build the pnet crate on Windows, Npcap must be installed:
1. Download and install Npcap: https://npcap.com/#download
2. Download and extract the Npcap SDK to a directory of your choice.
3. Set the `NPCAP_LIB_PATH` environment variable to the directory containing the files `Packet.lib` and `wcap.lib` in the extracted SDK.

E.g.
```sh
[System.Environment]::SetEnvironmentVariable("NPCAP_LIB_PATH", "C:\Libraries\npcap-sdk-1.15\Lib\x64", "User")
```
---

## Install Rust

### Windows
Download and install [Rust](https://www.rust-lang.org/tools/install).

### Linux
Install Rust via `rustup`:

```sh
curl --proto '=https' --tlsv1.2 https://sh.rustup.rs -sSf | sh
```

---

## Configure for Android

### 1️⃣ Install Android Studio
Download and install [Android Studio](https://developer.android.com/studio?hl=en).

### 2️⃣ Set `JAVA_HOME` Environment Variable

#### Linux
```sh
export JAVA_HOME=/opt/android-studio/jbr
```

#### Windows
```sh
[System.Environment]::SetEnvironmentVariable("JAVA_HOME", "C:\\Program Files\\Android\\Android Studio\\jbr", "User")
```

### 3️⃣ Install Android SDK & Tools

📌 **The following components must be installed via the SDK Manager:**

- **Android SDK Platform**  
- **Android SDK Platform-Tools**  
- **NDK (Side by Side)**  
- **Android SDK Build-Tools**  
- **Android SDK Command-line Tools**  

#### 📋 Installation Steps
1. **Open Android Studio**
2. Navigate to **Tools** > **SDK Manager**
3. In **SDK Platforms**, select the latest **Android SDK Platform**
4. Switch to the **SDK Tools** tab
5. Select the following items:
   - Android SDK Platform-Tools
   - NDK (Side by Side)
   - Android SDK Build-Tools
   - Android SDK Command-line Tools
6. Click **“Apply”** and wait for the installation to complete

### 4️⃣ Set `ANDROID_HOME` and `NDK_HOME`

#### Linux
```sh
export ANDROID_HOME="$HOME/Android/Sdk"
export NDK_HOME="$ANDROID_HOME/ndk/$(ls -1 $ANDROID_HOME/ndk)"
```

#### Windows
```sh
[System.Environment]::SetEnvironmentVariable("ANDROID_HOME", "$env:LocalAppData\\Android\\Sdk", "User")
$VERSION = Get-ChildItem -Name "$env:LocalAppData\\Android\\Sdk\\ndk"
[System.Environment]::SetEnvironmentVariable("NDK_HOME", "$env:LocalAppData\\Android\\Sdk\\ndk\\$VERSION", "User")
```

### 5️⃣ Add Android Targets with `rustup`
```sh
rustup target add aarch64-linux-android armv7-linux-androideabi i686-linux-android x86_64-linux-android
```
### 6️⃣ Install Dioxus
```
cargo install dioxus-cli --locked
```

An error similar to the one below might occur:
```
CMake Error at CMakeLists.txt:4 (cmake_minimum_required):
    Compatibility with CMake < 3.5 has been removed from CMake.

    Update the VERSION argument <min> value.  Or, use the <min>...<max> syntax
    to tell CMake that the project requires at least <min> but has been updated
    to work with policies introduced by <max> or earlier.

    Or, add -DCMAKE_POLICY_VERSION_MINIMUM=3.5 to try configuring anyway.
```

To fix this, install dioxus-cli from a binary (without building it yourself) using cargo-binstall.
```
cargo install cargo-binstall
cargo binstall dioxus-cli
```

### 7️⃣ Verify your setup
```
dx --version
```
Make sure that the `wasm32-unknown-unknown` Rust toolchain is installed:
```
rustup target list --installed
```
if not yet:
```
rustup target add wasm32-unknown-unknown
```

### 🎉 **Congratulations, you've installed everything and can start with the project!**
Run the application with the command:

```bash
cd AQappPath
dx serve
```

if the application had a backend (**actual case**):
```bash
cd AQappPath
dx serve --platform web
```
if you want to start the app in the emulator, [follow the instructions](https://dioxuslabs.com/learn/0.6/guide/bundle#).

## 🚀 Tips
Here are some links that may be useful for working with the project:

### Dioxus 
Here you can find the [Dioxus documentation](https://dioxuslabs.com/learn/0.6/).
