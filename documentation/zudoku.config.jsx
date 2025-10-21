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
                    "/devices/actuators/aqlight",
                  ],
                },
                "/devices/demultiplexer",
              ]
            },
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
                "/actions/aqlight-set-duty-action",
                "/actions/aqlight-set-mode-action",
                "/actions/aqlight-notify-input-registers-action",
              ]
            },
            {
              type: "category",
              label: "Events",
              icon: "zap",
              link: "/events",
              items: [
                "/events/clock-event",
                "/events/ds18b20-temperature-event",
                "/events/tds-sensor-value-event",
                "/events/simple-sensor-high-event",
                "/events/simple-sensor-low-event",
                "/events/and-event",
                "/events/or-event",
                "/events/not-event",
              ]
            },
            "routines",
            {
              type: "category",
              label: "Notifications",
              icon: "bell",
              link: "/notification-targets",
              items: [
                "/notification-targets/telegram"
              ]
            },
            "aquariums",
            "configuration-compare",
          ],
        },
      ],
    },
  ],
  redirects: [{ from: "/", to: "/introduction" }],
};

export default config;
