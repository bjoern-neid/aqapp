/** @type {import('zudoku').ZudokuConfig} */
const config = {
  site: {
    logo: {
      src: { light: "/logo-light.svg", dark: "/logo-dark.svg" },
      alt: "Zudoku",
      width: "130px",
    },
  },
  navigation: [
    {
      type: "category",
      label: "Documentation",
      items: [
        {
          type: "category",
          label: "Getting Started",
          icon: "sparkles",
          items: [
            "/introduction",
            "/quick-start",
          ],
        },
        {
          type: "category",
          label: "Advanced",
          icon: "settings",
          items: [
            "/esp",
            {
              type: "category",
              label: "Actions",
              icon: "check",
              link: "/actions",
              items: [
                "/actions/simple-pump-amount-action",
                "/actions/simple-pump-until-event-action",
                "/actions/ds18b20-notify-temperature-action",
                "/actions/tds-sensor-notify-value-action",
                "/actions/notify-action",
              ]
            },
            "/devices/sensors/simple-sensor",
            {
              type: "category",
              label: "Notifications",
              icon: "bell",
              link: "/notification-targets",
              items: [
                "/notification-targets/telegram"
              ]
            },
            {
              type: "category",
              label: "Devices",
              icon: "monitor-cog",
              link: "/devices",
              items: [
                {
                  type: "category",
                  label: "Sensors",
                  icon: "thermometer",
                  items: [
                    "/devices/sensors/simple-sensor",
                    "/devices/sensors/ds18b20",
                    "/devices/sensors/tds-sensor"
                  ],
                },
                {
                  type: "category",
                  label: "Actuators",
                  icon: "flashlight",
                  items: [
                    "/devices/actuators/simple-pump",
                  ],
                },
                "/devices/demultiplexer",
              ]
            }

          ],
        },
      ],
    },
  ],
  redirects: [{ from: "/", to: "/introduction" }],
};

export default config;
