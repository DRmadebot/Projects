# Architecture and Data Flow

## General flow

```text
User opens app
      |
      v
app/(tabs)/index.tsx loads saved location
      |
      +---- No saved location?
      |       |
      |       v
      |   Request GPS permission
      |       |
      |       v
      |   Reverse-geocode coordinates
      |
      v
lib/weather.ts fetches forecast from Open-Meteo
      |
      v
React state stores Place and WeatherData
      |
      v
The screen renders weather cards and icons
```

## Example city search flow

```text
User types in search.tsx
        |
        v
searchPlaces() calls Open-Meteo geocoding API
        |
        v
Matching places are returned as Place objects
        |
        v
User selects a place
        |
        v
selectPlace() saves coordinates in AsyncStorage
        |
        v
Today screen fetches weather for those coordinates
```

## State management

The app mainly uses React's local state:

- `useState` stores values that can change.
- `useEffect` runs code when dependencies change.
- `useCallback` prevents unnecessary recreation of functions.
- `useFocusEffect` reloads screens when Expo Router navigates back to them.

For a small weather app, local state is sufficient. AsyncStorage provides persistence between launches.
