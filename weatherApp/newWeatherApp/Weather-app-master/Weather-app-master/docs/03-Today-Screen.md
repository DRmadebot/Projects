# Explanation of app/(tabs)/index.tsx

This is the main weather screen displayed under the Today tab.

## Loading the location

The screen reads the selected place from AsyncStorage. If nothing has been saved:

1. It requests foreground location permission.
2. It reads the GPS coordinates.
3. It converts coordinates into a human-readable location using reverse geocoding.
4. It saves the resulting place.

If permission or GPS fails, the app continues to show the default selected place.

## Weather loading

`load()`:

- Sets loading to true.
- Gets the selected place.
- Calls `fetchWeather()`.
- Stores the result in state.
- Stores an error message if loading fails.

This screen reloads whenever Expo Router brings the tab back into focus.

## Weather display

The screen displays:

- Location name.
- Large current temperature.
- Weather label.
- Feels-like temperature.
- Humidity.
- Wind speed.
- Rain amount.
- Hourly forecast cards.

`Math.round()` converts decimal weather values into readable whole numbers.

## Hourly cards

The weather API supplies arrays of timestamps. The code combines each timestamp with the temperature and weather code at the same array index.

It then filters these entries so cards belong to the first day. `formatHour()` converts values such as `2026-11-04T15:00` into readable labels such as `3 PM`. If an entry matches the current hour, the label becomes `Now`.

The horizontal `ScrollView` allows the whole day to be viewed by swiping left and right.

## Pull to refresh and animations

`RefreshControl` allows the user to pull down and reload weather.

Two `Animated.Value` objects control:

- Opacity fading from 0 to 1.
- Vertical movement from 18 pixels down to the final position.

`Animated.parallel()` runs both animations together. `useNativeDriver: true` delegates supported movement to the native rendering system.
