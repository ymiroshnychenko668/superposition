/** @type {import('tailwindcss').Config} */
module.exports = {
    darkMode: ["selector", '[data-theme="dark"]'],
    content: [
        "*.html",
        "./src/app.rs",
        "./src/pages/**/*.rs",
        "./src/components/**/*.rs",
        "./src/hoc/**/*.rs",
    ],
    theme: {
        screens: {
            sm: "640px",
            md: "768px",
            lg: "1024px",
            "lg+": "1100px",
            xl: "1280px",
            "2xl": "1536px",
            "2.5xl": "1650px",
        },
        extend: {
            keyframes: {
                slideInFromBottom: {
                    from: {
                        transform: "translateY(100%)",
                        opacity: 0,
                    },
                    to: {
                        transform: "translateY(0)",
                        opacity: 1,
                    },
                },
                slideOutFromBottom: {
                    from: {
                        transform: "translateY(0)",
                        opacity: 1,
                    },
                    to: {
                        transform: "translateX(100%)",
                        opacity: 0,
                    },
                },
            },
            animation: {
                "slide-in-bottom": "slideInFromBottom 0.2s ease-out",
                "slide-out-bottom": "slideOutFromBottom 0.2s ease-in",
            },
        },
    },
    plugins: [require("daisyui")],
    daisyui: {
        themes: [
            {
                light: {
                    ...require("daisyui/src/theming/themes").light,
                    primary: "#086c63",
                    "primary-content": "#ffffff",
                    "base-100": "#ffffff",
                    "base-200": "#f5f7f9",
                    "base-300": "#dfe5ea",
                    "base-content": "#202d3b",
                    "--muted": "#536477",
                    "--number": "#3659a6",
                    "--control-border": "#becbd5",
                    "--selection": "#daefe9",
                    "--danger": "#b0333d",
                },
                dark: {
                    ...require("daisyui/src/theming/themes").dark,
                    primary: "#72d5be",
                    "primary-content": "#0c302b",
                    "base-100": "#1b242e",
                    "base-200": "#141b23",
                    "base-300": "#303d4b",
                    "base-content": "#e0e7ed",
                    "--muted": "#a2b2c2",
                    "--number": "#adbefa",
                    "--control-border": "#46586a",
                    "--selection": "#203e3f",
                    "--danger": "#ff9ba3",
                },
            },
        ],
    },
};
