# Entry and Support Files

## index.ts

The project originally used:

```ts
import { registerRootComponent } from 'expo';
import App from './App';

registerRootComponent(App);
```

Because `package.json` now sets `expo-router/entry` as the application entry point, Expo Router's entry file is used for routing and the legacy files are not part of the active screen flow.

## App.tsx

`App.tsx` was part of the original Expo starter template. It is currently not the active application entry because Expo Router is configured in `package.json`.

## global.css

This file activates Tailwind's generated CSS and is imported by the root layout:

```tsx
import '../global.css';
```

## nativewind-env.d.ts

This declaration file supplies NativeWind TypeScript types, allowing `className` to be recognized by JSX components.

## styles.d.ts

This declaration allows modules ending in `.css` to be imported in TypeScript:

```ts
declare module '*.css';
```

## tsconfig.json

It extends Expo's recommended TypeScript configuration and enables strict type checking.

## package-lock.json

This auto-generated file records the exact dependency versions installed in the project. It ensures consistent installation when another developer runs npm.
