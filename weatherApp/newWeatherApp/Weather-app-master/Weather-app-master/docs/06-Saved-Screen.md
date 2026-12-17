# Explanation of app/(tabs)/saved.tsx

This screen lists places saved through the city-search screen.

## Reading saved places

`load()` reads the saved-place JSON value from AsyncStorage and parses it back into an array:

```ts
const places: Place[] = JSON.parse(raw);
```

`useFocusEffect()` reloads the list whenever the user enters the Saved tab.

## Selecting a saved place

Pressing a place calls:

1. `selectPlace(place)`
2. `router.replace('/(tabs)')`

This changes the currently selected location and opens the Today tab.

## Removing a place

The close button calls `removePlace()`, then reloads the list. No confirmation dialog is used.

If the array is empty, the screen displays a helpful empty-state message and a button to open search.
