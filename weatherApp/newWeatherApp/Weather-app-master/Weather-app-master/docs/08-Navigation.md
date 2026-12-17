# Navigation Explanation

## Root layout

`app/_layout.tsx` defines the top level of Expo Router.

```tsx
<Stack>
  <Stack.Screen name="(tabs)" />
  <Stack.Screen name="search" />
</Stack>
```

- `(tabs)` contains the bottom navigation.
- `search` is a modal screen.
- `headerShown` is false so individual layouts control the headers.
- `expo-status-bar` controls the device status-bar style.

## Tab layout

`app/(tabs)/_layout.tsx` defines four tabs:

- Today
- Forecast
- Saved
- Settings

Each screen name corresponds to a file in the `(tabs)` directory. Expo Router automatically understands these paths.

`@expo/vector-icons` supplies the line icons used by the tab bar.

## File-based routing

Expo Router does not require manually registering every route in one central configuration. A route is generated from the file path:

| File | Route |
|---|---|
| `app/(tabs)/index.tsx` | Main Today tab |
| `app/(tabs)/forecast.tsx` | Forecast tab |
| `app/(tabs)/saved.tsx` | Saved tab |
| `app/(tabs)/settings.tsx` | Settings tab |
| `app/search.tsx` | Search modal |
