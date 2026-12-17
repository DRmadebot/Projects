# AsyncStorage and Persistence

AsyncStorage stores small values locally on the device.

## Storage keys

The app uses named keys from `lib/weather.ts`:

- `@atmos:selected-place`
- `@atmos:saved-places`
- `@atmos:units`

Named constants prevent spelling mistakes in repeated storage operations.

## Selected place

The selected place is stored as a JSON string:

```ts
JSON.stringify(place)
```

When reading it, the app reverses the process:

```ts
JSON.parse(value)
```

## Saved places

The saved list stores a JSON array of place objects. Each operation reads the current array, changes it, and writes the updated array.

## Important difference

AsyncStorage persists only small application state. It does not store live weather data by default, so current weather must be fetched again from Open-Meteo.
