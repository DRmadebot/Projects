# Explanation of app/search.tsx

This modal screen lets the user find a city.

## Search debouncing

Every change to the text starts a 350 ms timer:

```ts
useEffect(() => {
  const timer = setTimeout(..., 350);
  return () => clearTimeout(timer);
}, [query]);
```

The cleanup function cancels the previous timer when the query changes. This prevents the app from contacting the API after every individual key press, reducing network requests.

## Search results

The `searchPlaces()` service returns matching locations. Results are rendered with:

- City name.
- Administrative region.
- Country.
- Bookmark button.

## Selecting a location

Pressing a result:

1. Calls `selectPlace()`.
2. Saves latitude and longitude locally.
3. Uses `router.dismissTo()` to close the modal and return to the tabs.

## Bookmarking a location

Pressing the bookmark icon calls `savePlace()`. The function checks latitude and longitude before adding it to the saved-place list, preventing exact duplicates.
