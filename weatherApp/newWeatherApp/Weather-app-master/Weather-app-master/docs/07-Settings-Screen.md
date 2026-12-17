# Explanation of app/(tabs)/settings.tsx

This screen provides location and unit controls.

## Current GPS location

Pressing “Use current location” requests foreground location permission with:

```ts
Location.requestForegroundPermissionsAsync()
```

If permission is granted, the app obtains coordinates, reverse-geocodes the result, and saves it with `selectPlace()`.

The place name tries several possible address fields:

- city
- district
- subregion
- region
- street
- formatted address

This provides better compatibility with location providers that return different address data.

## Unit switch

The switch is connected to local React state. Its new value is also saved in AsyncStorage under the unit key.

## Default location

The restore button calls `selectPlace(DEFAULT_PLACE)`, changing the selected place back to San Francisco.

## Current limitation

The unit preference is stored, but the weather request currently does not yet pass a unit system to Open-Meteo. The numerical values are therefore still Open-Meteo's default Celsius result with metric wind values.
