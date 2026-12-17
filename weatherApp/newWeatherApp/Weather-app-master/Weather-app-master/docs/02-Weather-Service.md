# Explanation of lib/weather.ts

This file is the application's weather and storage service. It keeps API and persistence logic out of the visual components.

## `Place`

```ts
export type Place = {
  name: string;
  latitude: number;
  longitude: number;
  country?: string;
  admin1?: string;
};
```

Weather APIs use coordinates rather than city names. Therefore, every place contains latitude and longitude. Optional fields provide a readable location description.

## `WeatherData`

`WeatherData` describes the shape of the API response:

- `current`: current temperature and atmospheric measurements.
- `hourly`: temperatures, weather codes, and rain probability for hourly periods.
- `daily`: maximum/minimum temperature, weather codes, sunrise, and sunset.

TypeScript uses this structure to catch mistakes while writing code.

## `searchPlaces()`

This function:

1. Returns immediately for an empty query.
2. URL-encodes the city name.
3. Calls the Open-Meteo geocoding API.
4. Converts raw API records into the app's `Place` format.
5. Throws an error when the HTTP request fails.

The geocoding endpoint is different from the weather endpoint because it converts names into coordinates.

## `fetchWeather()`

This function sends latitude and longitude to Open-Meteo and asks for selected current, hourly, and daily fields. It creates a URLSearchParams object, checks that the HTTP response succeeded, and returns the JSON object.

No API key is required by Open-Meteo.

## Storage functions

- `getSelectedPlace()` reads the last selected place.
- `selectPlace()` saves the selected place.
- `savePlace()` adds a location if the coordinates are not already saved.
- `removePlace()` filters a location out of the saved list.

If no saved place exists, the app falls back to San Francisco.

## Weather codes

`weatherMeta()` converts WMO weather codes from Open-Meteo into a readable label, icon, and accent color.

For example:

- `0` means clear sky.
- `1-3` represent cloudy conditions.
- Rain codes produce a rain icon.
- Snow codes produce a snow icon.
- Thunderstorm codes produce a storm icon.
