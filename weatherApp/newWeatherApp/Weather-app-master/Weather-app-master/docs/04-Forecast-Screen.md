# Explanation of app/(tabs)/forecast.tsx

This screen displays Open-Meteo's seven-day daily forecast.

## Loading

The screen reads the selected place and calls `fetchWeather()`. `useFocusEffect()` reloads forecast data whenever the screen becomes active.

## Mapping daily data

`weather.daily.time.map()` loops through every forecast date. The code uses `index` to retrieve related values from parallel arrays:

- `weather.daily.weather_code[index]`
- `weather.daily.temperature_2m_max[index]`
- `weather.daily.temperature_2m_min[index]`

This is necessary because Open-Meteo stores data as arrays rather than a list of complete objects.

## Date display

The first entry is labelled `Today`. Later entries use JavaScript `Date` formatting to show weekdays such as `Mon` or `Tue`. The full date is shown as a month and day.

## Forecast row

Each row contains:

- Day and date.
- Weather icon.
- Text condition.
- Maximum temperature.
- Minimum temperature.

A vertically scrolling list displays all seven days.
