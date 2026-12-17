# Styling and NativeWind

## NativeWind

NativeWind allows React Native components to use Tailwind-style classes:

```tsx
<View className="flex-row rounded-[24px] bg-gray-50 px-2 py-5">
```

NativeWind converts these utility classes into React Native style properties.

## Example classes

- `flex-1`: fills the available space.
- `flex-row`: places children horizontally.
- `items-center`: centres children on the cross-axis.
- `justify-between`: places children at opposite ends.
- `rounded-[24px]`: sets a 24-pixel border radius.
- `bg-white`: sets a white background.
- `text-gray-900`: sets dark text.

## Global stylesheet

`global.css` imports Tailwind base, component, and utility styles:

```css
@tailwind base;
@tailwind components;
@tailwind utilities;
```

## Tailwind configuration

`tailwind.config.js` tells Tailwind which source folders contain classes:

```js
content: ['./app/**/*.{js,jsx,ts,tsx}', './components/**/*.{js,jsx,ts,tsx}']
```

This lets Tailwind scan screens and components for utility classes.
