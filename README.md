# AQapp

This is an Android application for controlling and configuring an automated aquarium. The app is written in Rust, using [Tauri](https://tauri.app/) and [Dioxus](https://dioxuslabs.com/).

## 📌 Getting Started
A step-by-step guide on installing the necessary dependencies for a Tauri project. 

👉 Find current information and alternative installation paths on the official website: [Tauri Prerequisites](https://tauri.app/start/prerequisites/)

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
### 🎉 **Congratulations, you've installed everything and can start with the project!**
Run the application with the command:

```bash
cd AQappPath
cargo tauri android dev
```

## 🚀 Tips
Here are some links that may be useful for working with the project:

### Create a new project
If you want to learn how to create a new project, [visit the website](https://tauri.app/start/create-project/#using-create-tauri-app).

### Dioxus 
Here you can find the [Dioxus documentation](https://dioxuslabs.com/learn/0.6/).