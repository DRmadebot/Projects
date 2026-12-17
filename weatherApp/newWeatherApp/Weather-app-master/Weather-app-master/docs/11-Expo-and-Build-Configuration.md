# Expo and Build Configuration

## package.json

`package.json` contains dependency versions and commands.

Important scripts:

- `npm run start`: starts the Expo development server.
- `npm run android`: opens the Android target.
- `npm run web`: starts the web target.
- `npm run ios`: opens the iOS target on macOS.

`main` is configured as `expo-router/entry`, allowing Expo Router to become the application's entry point.

## app.json

`app.json` contains Expo application configuration:

- application name and version
- URL scheme `atmos`
- portrait orientation
- light interface
- Android package icon settings
- web favicon
- Expo Router and status-bar plugins

## babel.config.js

This configuration tells Metro and Babel which presets to use:

- `babel-preset-expo` supports Expo applications.
- NativeWind's JSX preset is enabled.
- The Reanimated plugin supports native animation behavior.

## metro.config.js

Metro is React Native's JavaScript bundler. This file integrates the NativeWind Metro transformer and points it to `global.css`.

## TypeScript configuration

`tsconfig.json` extends Expo's TypeScript base configuration and enables strict checking. Strict mode helps detect invalid types earlier.
