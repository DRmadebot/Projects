# Atmos: Project Overview

## What the application does

Atmos is an Android-first, cross-platform weather application built with Expo and React Native. It:

- Finds the user's location and requests weather from Open-Meteo.
- Allows users to search for another city.
- Shows current temperature, weather condition, humidity, wind, rain, and feels-like temperature.
- Displays hourly weather for the day and a seven-day forecast.
- Saves locations on the device.
- Uses a minimal light interface.

## Technology choices

| Technology | Purpose |
|---|---|
| Expo | Builds and runs the React Native application across platforms |
| React Native | Creates native mobile user-interface components |
| TypeScript | Adds static type checking to JavaScript |
| Expo Router | Provides file-based navigation |
| NativeWind | Allows Tailwind-style utility classes in React Native |
| Open-Meteo | Supplies geocoding and weather data without requiring an API key |
| AsyncStorage | Permanently stores selected and saved places |
| expo-location | Requests location permission and GPS coordinates |

## Main folders

- `app/`: screens and navigation files.
- `app/(tabs)/`: bottom-tab screens.
- `components/`: reusable interface components.
- `lib/`: weather API, data types, and storage functions.
- `docs/`: explanation files for this project presentation.

## Important idea

The app separates responsibilities:

1. Screens control the interface.
2. `lib/weather.ts` communicates with APIs and storage.
3. Shared components render repeated UI.
4. Layout files define navigation.

This makes the code easier to understand, maintain, and extend.
