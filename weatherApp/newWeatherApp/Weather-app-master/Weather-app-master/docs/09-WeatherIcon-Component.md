# Explanation of components/WeatherIcon.tsx

This reusable component translates a weather code into a visible icon.

## Properties

- `code`: WMO weather code from Open-Meteo.
- `size`: icon dimensions.
- `color`: optional custom icon color.

The component calls `weatherMeta(code)` and selects the icon and default accent color:

```tsx
<Ionicons
  name={meta.icon}
  size={size}
  color={color ?? meta.accent}
/>
```

Using the `??` operator means the icon uses `color` when provided; otherwise it uses the condition's default accent color.

## Why reuse a component?

The icon appears on the Today and Forecast screens. Centralizing it ensures that all icons behave consistently and prevents duplicated mapping logic.
