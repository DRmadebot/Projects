# GPS Location Explanation

## Location flow

The Today screen and Settings screen use the Expo Location module.

1. Request permission.
2. Obtain latitude and longitude.
3. Reverse-geocode coordinates into an address.
4. Create a `Place`.
5. Store the place.
6. Fetch weather using the coordinates.

## Permission

The app uses:

```ts
Location.requestForegroundPermissionsAsync()
```

On Android, permission is requested while the app is actively being used.

## Accuracy

The automatic Today-screen request uses `Location.Accuracy.Balanced`. This avoids unnecessary battery use while providing suitable weather-location accuracy.

## Reverse geocoding

Reverse geocoding converts:

```text
latitude, longitude
```

into a location name such as:

```text
Kolkata, West Bengal, India
```

The available address fields vary by device and platform, so the app checks several fallback fields.
