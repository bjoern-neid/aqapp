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
        {
          type: "category",
          label: "Useful Links",
          collapsible: false,
          icon: "link",
          items: [
            {
              type: "link",
              icon: "book",
              label: "Zudoku Docs",
              to: "https://zudoku.dev/docs/",
            },
          ],
        },
      ],
    },
    {
      type: "link",
      to: "/api",
      label: "API Reference",
    },
  ],
  redirects: [{ from: "/", to: "/introduction" }],
  apis: [
    {
      type: "file",
      input: "./apis/openapi.yaml",
      path: "/api",
    },
  ],
};

export default config;
