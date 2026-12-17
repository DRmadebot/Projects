# WeatherApp — Complete Code Walkthrough for Teammates

> **Audience:** You're a programmer. You know JS/Python/C++/whatever, but you've never written React / React Native. This README assumes zero React knowledge and explains *why* the code looks the way it does, not just *what* it does.
>
> **App:** A mobile (Expo / React Native) weather app. Shows *current location* weather on launch, lets you search cities via Open-Meteo, shows hourly + 7-day forecast, and lets you bookmark places. No backend, no API key.

---

## Table of Contents

1. [Setup — How to run it](#1-setup--how-to-run-it)
2. [The 10-minute React mental model (read this first)](#2-the-10-minute-react-mental-model-read-this-first)
3. [Project layout](#3-project-layout)
4. [`index.js` — Entry point](#4-indexjs--entry-point)
5. [`App.js` — The brain (states, effects, search, tabs)](#5-appjs--the-brain)
6. [`storage.js` — Saved places](#6-storagejs--saved-places)
7. [`components/*` — Presentational components](#7-components--presentational-components)
8. [Data flow end-to-end](#8-data-flow-end-to-end)
9. [External APIs](#9-external-apis)
10. [React Native specifics you must know](#10-react-native-specifics-you-must-know)
11. [Common beginner traps — specifically called out in this codebase](#11-common-beginner-traps--specifically-called-out-in-this-codebase)
12. [Bugs, dead code, and tech debt already in the repo](#12-bugs-dead-code-and-tech-debt-already-in-the-repo)
13. [How to debug & extend this app](#13-how-to-debug--extend-this-app)
14. [Glossary](#14-glossary)

---

## 1. Setup — How to run it

### Prerequisites

- Node.js 18+ (`node -v` to check)
- `npm` — comes with Node
- An Android/iOS phone with **Expo Go** installed, *or* an Android emulator / iOS simulator

### Install & start

```bash
cd D:\Projects\weatherApp\WeatherApp   # or wherever you cloned it
npm install                              # installs deps from package.json
npx expo start                         # starts the Metro dev server
```

`npx expo start` prints a QR code. Scan it with Expo Go (Android/iOS). The app reloads automatically when you save a file.

Other scripts (in `package.json`):

| Script | What it does |
|---|---|
| `npm start` / `npx expo start` | Start dev server |
| `npm run android` / `npx expo start --android` | Start + open Android emulator |
| `npm run ios` | Start + open iOS simulator |
| `npm run web` | Start as a web app (React Native Web) |

> **Important:** This project is **vanilla Expo**, not the Expo Router system mentioned in `AGENTS.md`. The app does *not* use `src/app/` routes or navigation libraries. Tabs are just a `useState('home')` toggle (see §5.7). If you add real navigation later, follow `AGENTS.md` then.

### Permissions

On first launch the app calls `Location.requestForegroundPermissionsAsync()`. You **must grant it** in Expo Go or the app silently aborts location lookup (see `App.js` §5.4) and shows `Loading` forever until you search manually. That's intentional graceful degradation, not a crash.

### Location permission in config

`app.json` currently has **no `permissions` array** for `ACCESS_FINE_LOCATION` / `NSLocationWhenInUseUsageDescription`. On a dev build / EAS build you will need to add them (see §13). Expo Go tolerates this; a standalone build often won't.

---

## 2. The 10-minute React mental model (read this first)

If you skip everything else, read this section. It explains 90% of the "weird" code.

### 2.1 React is *not* "JS that manipulates the DOM"

In the HTML/JS world you might write:

```js
document.getElementById('title').textContent = cityName;
document.getElementById('title').className += ' loading';
```

Imperative: *find the node, mutate it.*

React does the opposite — **declarative**:

```js
// App.js (simplified)
function App() {
  const [cityName, setCityName] = useState('Loading');
  return <Text>{cityName}</Text>;
}
```

You describe: *"If the state is `Paris`, the UI should show `Paris`."* React figures out how to update the phone screen. You never touch the DOM/view hierarchy directly.

**Practical consequences:**

- Screen = **a function of state**. Same input state → same screen, always. (This is why React is so easy to reason about and test.)
- To change the screen, you **change state**, and React re-renders.
- You cannot "just update a variable" and expect the screen to change. React has no idea you mutated a local variable. More on this below.

### 2.2 Everything is a function that returns JSX

A **component** is just a JS function that returns JSX (the `<View>...</View>` markup). In this codebase:

```js
// components/Current.js
const Current = ({ weather }) => {
  // ... compute values ...
  return (
    <View>
      <Text>27°C</Text>
    </View>
  );
};
```

That's the whole pattern: `function Name(props) { return <SomeJSX/>; }`.

- Components **must start with a capital letter** (`Current`, `App`, `Places`) so React knows "this is a component, not an HTML tag." Lowercase = native/view tag.
- Props — the `{ weather }` — is the argument React passes in. It's `props.weather`. Destructuring `{ weather }` is just shorthand for `props.weather`.
- When React calls `Current({ weather: ... })`, it runs `Current` and gets back a JSX tree it can render.

> **Why not classes?** Older React used `class App extends Component`. This codebase uses *function components + hooks*, the modern idiomatic way. Don't mix them.

### 2.3 JSX is not HTML — it's JavaScript

JSX looks like XML but it compiles to JS objects describing the UI.

```jsx
<Text style={styles.title}>Hello {name}</Text>
```

Transpiles roughly to:

```js
React.createElement(Text, { style: styles.title }, "Hello ", name)
```

Key rules that trip up newcomers:

| Rule | Example | Why |
|---|---|---|
| `{...}` = "run JavaScript here" | `{value}`, `{cond && <View/>}`, `{items.map(...)}` | This is the *only* way to embed JS logic in JSX |
| No `class=` | `style={...}` | `class` is a JS reserved word. RN uses `style`. |
| No nested `<div>` strings | `"Hello"` alone crashes in RN | In RN, raw text **must** be inside `<Text>`. `<View>Hello</View>` → red screen error. |
| Every tag closed / self-closed | `<View>...</View>` or `<View />` | It's JS, not forgiving HTML |
| Comments are `{/* ... */}` | `{/* TODO */}` | `//` inside JSX is *rendered as text* (!) |
| Attributes with `{}` are JS, with `""` are strings | `style={styles.x}` vs `size={21}` (number) vs `size="21"` (string — wrong) | Quotes = string; braces = value |

```jsx
// WRONG in React Native:
<View>Hello world</View>

// RIGHT:
<Text>Hello world</Text>
```

### 2.4 The render cycle: `state -> render -> screen`

```
      ┌─────────────────────┐
      │  1. You call a      │
      │     setState(...)   │
      └──────────┬──────────┘
                 │ React queues a re-render
      ┌──────────▼──────────┐
      │  2. React calls     │
      │     your function   │
      │     AGAIN from the  │
      │     top             │
      └──────────┬──────────┘
                 │ returns fresh JSX
      ┌──────────▼──────────┐
      │  3. React diffs     │
      │     old vs new JSX  │
      │     and updates the │
      │     native view tree│
      └─────────────────────┘
```

Taglines you'll hear:

> **"UI = f(state)."**

If you want a different screen, change state. If you change state, you get the new screen. Nothing else matters.

### 2.5 Why we use `useState` instead of "just updating variables"

This is the #1 question from newcomers. Example from `App.js`:

```js
const [newPlace, setNewPlace] = useState("");
```

**Why not `let newPlace = "";` and `newPlace = typedText;`?**

Because a plain variable:

1. **Is thrown away every render.** When React re-renders, your function runs again from scratch. `let newPlace = ""` resets to `""` each time → whatever the user typed would be lost on every re-render.
2. **React doesn't know you changed it.** Even if you mutated `newPlace` to `"Paris"`, React never re-renders because you never told React "hey, state changed, please redraw." The screen stays stale.
3. **React *does* know about `useState`.** The `[value, setValue] = useState(initial)` pair is React's memory:
   - `value` — current value (read-only from your perspective).
   - `setValue(newValue)` — **the only sanctioned way** to change it. Calling it tells React "re-render me with the new value."
   - On the next render, `useState` returns the *stored* value, not the initial value.

Analogy for a non-React programmer: `useState` is React's **observable / reactive variable** (think MobX `observable`, Vue `ref`, Svelte `$:` store, or a Qt signal). Assigning to a plain `let` is invisible to the framework; calling the setter triggers the reactive pipeline.

```js
// Plain variables — CLUNKY and BROKEN in React:
let count = 0;
function increment() { count++; }
return <Text>{count}</Text>; // Screen never updates: React never re-rendered.

// useState — CORRECT:
const [count, setCount] = useState(0);
function increment() { setCount(count + 1); } // Tells React to re-render.
return <Text>{count}</Text>; // Shows new count.
```

**One more nuance:** `setValue` is *asynchronous*. Calling `setCount(5)` doesn't instantly change `count` on the next line; it queues an update. On the next render, `count` will be `5`.

#### Functional updates: `setShowSearch(s => !s)` vs `setShowSearch(!showSearch)`

You'll see both shapes in this file. The functional form is critical:

```js
// In App.js:
<Pressable onPress={() => setShowSearch(s => !s)}>
```

vs.

```js
<Pressable onPress={() => setShowSearch(!showSearch)}>
```

They look equivalent, but they're not when updates are queued or batched:

- `!showSearch` reads the *stale* closure value of `showSearch` at the moment the handler was **created** (render time).
- `s => !s` receives the *latest* queued value and computes from that.

This codebase always uses the functional form for toggles (`setShowSearch`, `setSavedPlaces` via storage) because it's correct under rapid taps and concurrent updates. **Rule of thumb: if the new state depends on the old state, use the functional form.**

### 2.6 Props: parent → child data

Parent **passes data down** via props. Child **receives props as one object**.

```jsx
// Parent (App.js):
<Current weather={placeWeather.current} />

// Child (Current.js):
const Current = ({ weather }) => {
  if (!weather) return null;
  const temp = weather.variables(0).value();
  return <Text>{temp}°C</Text>;
};
```

- Props are **read-only** in the child. Child cannot mutate `props.weather` directly; it must ask the parent to change via a callback (below).
- "Lifting state up": All mutable state lives in `App` (the parent). `Current`, `Daily`, `Hourly`, `Saved` are *dumb* — they render whatever props they get. This is the standard React pattern. It means `App` is the single source of truth, and components are reusable/testable.

### 2.7 Callbacks as props: `onSelect`, `onRemove`, `onPress`

Children don't own state, so they **notify** the parent by calling a function the parent passed in.

```jsx
// Parent:
<Saved places={savedPlaces} onSelect={openSaved} onRemove={removeSaved} />

// Child:
const Saved = ({ places, onSelect, onRemove }) => {
  // ...
  <Pressable onPress={() => onSelect(place)}> // when tapped, tell parent "this place selected"
  <Pressable onPress={() => onRemove(place)}> // when tapped, tell parent "remove this"
};
```

- Parent passes **the function reference** (`onSelect={openSaved}`), not the result (`onSelect={openSaved()}` — which would call it immediately during render and give `undefined`).
- Child *calls* the function when the event happens.
- This is exactly props drilling / the observer pattern you already know from OOP. Naming convention: `onXxx` for event handlers, as required by RN (`onPress`, `onChangeText`).

### 2.8 `useEffect`: side-effects after render

`useState` manages *what the UI is*. `useEffect` manages *things that must happen when state changes*: network requests, location lookup, storage.

```js
// App.js — example 1:
useEffect(() => {
  getSavedPlaces().then(setSavedPlaces);
}, []); // run once on mount
```

**Structure:** `useEffect(effectFn, deps)` where:

| Argument | Meaning |
|---|---|
| `effectFn` | Function to run **after** the render is painted to screen |
| `deps` | "Re-run when *these* values change." An array of state/prop values. `[]` = run once on mount / never re-run. |

**Why an anchor dependency array?**

- `[]` → "Not dependent on anything → run once on mount."
- `[place]` → "Re-run when `place` changes" (search triggered).
- `[selectedPlace]` → "Re-run when the user picks a place / location arrives."
- No array at all → "Run after *every* render" (almost never what you want; can cause infinite loops).

**Common footguns:**

1. **Missing deps bug:** effect uses `selectedPlace` but deps omit it → stale closure. Works first time, bugs on subsequent changes.
2. **Effect loops:** effect calls `setSomething` which triggers re-render which triggers effect again. Always guard (`if (!selectedPlace) return;`, `if (place === "") return;` — this codebase does this, see §5.4).
3. **`useEffect` is not an event handler:** It runs after render, not inside the `onPress`. You cannot `await` inside it directly (see §5.4 for the `const getX = async () => {...}; getX();` idiom).

### 2.9 `key` in lists

```jsx
{places.map(place => (
  <Pressable key={place.id} ...>
))}
```

React needs to *identify* list items across renders to diff efficiently. `key` = a stable unique ID (like a database primary key). It must be **unique within that list** and **stable** (changing keys each render destroys reconciliation).

- For search results: `key={place.id}` (Open-Meteo's unique ID).
- For saved: `key={\`${place.latitude}-${place.longitude}\`}` (lat/lng *are* the identity — see `storage.js` `samePlace`).
- For time series: `key={time}` / `key={date}` (timestamp is unique).
- **Never** use array index as key if items can reorder/insert *unless you really mean position* ("this item at position 3, regardless of identity").

> **No key → warning in console + buggy UI** (React may patch the *wrong* DOM/view node when the list changes).

### 2.10 Conditional rendering

Three idioms, all in this codebase:

```jsx
// 1. Short-circuit AND — show if true, else render nothing:
{showSearch && (
  <View> ... search box ... </View>
)}

// 2. Ternary — show one of two:
{tab === 'home' ? <ScrollView>...</ScrollView> : <Saved ... />}

// 3. Early return in the component body:
const Current = ({ weather }) => {
  if (!weather) return null;      // renders nothing
  // ...
};
```

`{cond && <View/>}` — if `cond` is `false`, React renders `false` = nothing. If `cond` is `null` (initial weather state), `null && ...` = `null` = nothing.

> **Careful:** `{0 && <X/>}` renders `0` on screen (!) because `0` is falsy but React renders numbers. Always use `!!cond`, `cond !== null`, or ternaries when `cond` could be `0` or `""`. This codebase guards with `!!` (`!!selectedPlace`) and explicit comparisons for this reason.

### 2.11 Controlled components (TextInput)

```jsx
<TextInput
  value={newPlace}
  onChangeText={setNewPlace}   // pass the setter directly
  placeholder="Search for a city..."
/>
```

- `value={newPlace}` + `onChangeText={setNewPlace}` = **controlled**: React *owns* the text. The input *cannot* show anything other than the state value. Typing fires `setNewPlace(text)` → re-render → new value comes back into `value` → user sees it. Single source of truth.
- **Why not `defaultValue` + reading the ref later?** Uncontrolled inputs are imperative (grab the DOM node value in an event handler). Controlled is simpler to reason about and fits "UI = f(state)".
- Why pass `setNewPlace` directly? Because `onChangeText` expects `value => void` (takes the new string), and `setNewPlace` has exactly that signature `(newValue) => void`. See §11 for the full `onPress={fn}` vs `onPress={() => fn()}` breakdown.

### 2.12 Styling in React Native

- No CSS selector engine, no media queries, no `rem` units. Just JS objects passed to `style`.
- `StyleSheet.create({ ... })` — documents "these are *our* styles," enables some optimizations, and keeps styles out of the render function (so they're created once, not on each render). You *can* also inline `style={{...}}` but it's recreated every render.
- `style` accepts an object **or an array of objects** (later overrides earlier) — used in `Saved.js` and `Current.js` for conditional styles:
  ```js
  style={[styles.metric, last && { borderRightWidth: 0 }]}  // first is base, second overrides if `last`
  ```
- RN layout is **Flexbox-only**, `flexDirection: 'row'` = side-by-side, `'column'` = stacked (default). `flex: 1` = "grow to fill available space". That's the entire layout system. No `float`, no `position: absolute` tricks like web (though `absolute` exists if needed).
- Text **must** be wrapped in `<Text>`. `<View>Hello</View>` crashes with "Text strings must be rendered within a <Text> component."

---

## 3. Project layout

```
WeatherApp/
├── index.js                 ← Entry: registers App as the root component
├── App.js                   ← Main screen: all state, search, tabs, weather fetch
├── storage.js               ← AsyncStorage helpers for saved places (no React here)
├── app.json                 ← Expo/app config: name, icon, orientation, colors
├── package.json             ← Deps & scripts (Expo ~58, React 19, RN 0.88)
├── components/
│   ├── Current.js           ← "Now" weather: big temp, humidity/wind/rain metrics
│   ├── Hourly.js            ← Horizontal scroll: next ~24h temps + icons
│   ├── Daily.js             ← Horizontal scroll: 7-day cards
│   ├── Saved.js             ← Saved places list (bookmark tab)
│   └── WeatherIcon.js       ← Maps WMO weather code → Ionicons icon + color
├── assets/                  ← Icons, splash, favicon (PNGs referenced in app.json)
└── AGENTS.md                ← Dev guidance (Expo version warning — see §10.5)
```

> **File size note:** `App.js` is ~305 lines and holds 7 state variables + 4 effects + all screens. That's fine for a small app, but it's the natural place to split into `hooks/useWeather.js`, `hooks/useLocation.js`, `hooks/useSavedPlaces.js` as it grows. See §13 for refactoring guidance.

---

## 4. `index.js` — Entry point

```js
import { registerRootComponent } from 'expo';
import App from './App';

// registerRootComponent calls AppRegistry.registerComponent('main', () => App);
// It also ensures that whether you load the app in Expo Go or in a native build,
// the environment is set up appropriately
registerRootComponent(App);
```

**Why we need this file at all:** React Native is not a browser. There's no `<script src="App.js">`. React Native's `AppRegistry` needs to know *which* component is the root — `registerRootComponent(App)` tells it "render `<App/>` as the top-level screen."

**The comment in the file is from the Expo template and is accurate:** `registerRootComponent` handles Expo Go vs native build setup. You should never need to edit this file.

---

## 5. `App.js` — The brain

> This is the ~300-line heart of the app. Everything funnels through it: location, search, weather fetch, saved places, two tabs. I'll walk through it top-to-bottom.

### 5.1 Imports (lines 1–11)

```js
import { StatusBar } from 'expo-status-bar';
import { StyleSheet, View, Text, TextInput, Button, ScrollView, Pressable } from 'react-native';
import React, { useState, useEffect } from 'react';
import { fetchWeatherApi } from "openmeteo";
import Current from './components/Current';
import * as Location from 'expo-location';
import Daily from './components/Daily';
import Hourly from './components/Hourly';
import { Ionicons } from '@expo/vector-icons';
import { getSavedPlaces, savePlace, removePlace } from './storage';
import Saved from './components/Saved';
```

| Import | What it is | Why |
|---|---|---|
| `expo-status-bar` | Controls the phone's status bar (time, battery) | `<StatusBar style="auto"/>` in JSX |
| `react-native` | RN primitives | `View` (div), `Text`, `TextInput`, `Button`, `ScrollView`, `Pressable`, `StyleSheet`, `View` |
| `react` + `useState, useEffect` | Core React | Hooks (functions that let function components use state/effects) |
| `openmeteo` | JS SDK for Open-Meteo API | `fetchWeatherApi(url, params)` wraps fetch + decodes binary buffers into objects with `.current()`, `.hourly()`, `.daily()` |
| `expo-location` | Native location services | `requestForegroundPermissionsAsync`, `getCurrentPositionAsync`, `reverseGeocodeAsync` |
| `@expo/vector-icons` | Icon font (`Ionicons`) | `<Ionicons name="sunny" />` etc. No emoji needed |
| `./components/*` | Our own components | `Current`, `Hourly`, `Daily`, `Saved` |
| `./storage` | Our AsyncStorage helpers | `getSavedPlaces`, `savePlace`, `removePlace` |

> **Note:** Only the Expo libraries need `npx expo install <package>` (pins to SDK-compatible versions). `openmeteo`, `react` are plain npm. After adding a *native* library (`expo-location`), Expo Go may need a dev build — see `AGENTS.md`.

### 5.2 `Places` helper component (lines 13–29)

```jsx
const Places = ({ places, onSelect }) => {
  return (
    places.map(
      place => (
        <Pressable
          key={place.id}
          onPress={() => onSelect(place)}
          style={styles.placeItem}
        >
          <Text style={styles.placeName}>{place.name}</Text>
          <Text style={styles.placeLocation}>
            {place.admin1}, {place.country}
          </Text>
        </Pressable>
      )
    )
  );
};
```

**What it does:** Renders one tappable `<Pressable>` card per search result. Shows the city name + `admin1, country` (e.g. "Paris — Île-de-France, France").

**React intricacies here:**

1. **Why a separate component instead of inlining in `App`?** Keeps `App`'s JSX readable, makes `Places` reusable/testable, and demonstrates the parent→child props pattern cleanly. Defined *outside* `App` so it isn't recreated every render (see §11.7 — if you define a component *inside* `App`, React sees a new component type each render and remounts it, losing state).
2. **`places.map(...)` returns an *array* of JSX elements.** React is happy to render an array directly. No extra wrapper needed. You *could* wrap in a `<View>` if you needed a container, but returning the array is idiomatic.
3. **`key={place.id}`** — Open-Meteo geocoding API returns `results[].id` (unique per place). That's the stable identity for reconciliation (§2.9).
4. **`onPress={() => onSelect(place)}`** vs `onPress={onSelect}` — we need to pass **`place`** *with* the press. `onPress={onSelect}` would call `onSelect(event)` where `event` is the press event, not `place`. The arrow closure `() => onSelect(place)` captures `place` from the enclosing `.map` iteration and calls `onSelect(place)` when tapped. This is the *per-iteration closure* pattern (§11.2 for the full story).
5. **Why `{place.name}` inside `<Text>`?** JSX text needs braces for dynamic values; plain string children in RN must be inside `<Text>` (§2.3). `{place.name}` is valid because it's *inside* `<Text>`.
6. **Pros/cons of no `ScrollView` here:** `Places` returns a plain array. Items live *inside* `App`'s outer `<ScrollView>` (line 173), so the whole home screen scrolls as one page. Fine for ≤5 results.

### 5.3 All the state in `App` (lines 31–43)

```js
const App = () => {
  const [newPlace, setNewPlace] = useState("");
  const [showSearch, setShowSearch] = useState(false);
  const [place, setPlace] = useState("");
  const [places, setPlaces] = useState([]);
  const [savedPlaces, setSavedPlaces] = useState([]);
  const [selectedPlace, setSelectedPlace] = useState(null);
  const [placeWeather, setPlaceWeather] = useState({
    current: null, hourly: null, daily: null
  });
  const [tab, setTab] = useState('home');
  // ...
};
```

**Why 7 separate `useState` calls instead of one big object?** React hooks are identified by *call order*, not by name. Each `useState` is an independent tracked slot. Separate variables are clearer: `setPlace` only triggers re-renders for `place` changes conceptually (though *all* re-renders re-run the whole function). It's idiomatic to split unrelated concerns into separate state slots. Grouping is only needed when values *must* change together (e.g. `lat`+`lng` in one object to avoid tearing).

**Full state inventory and lifecycle:**

| State | Initial | Changes when | Role |
|---|---|---|---|
| `newPlace` | `""` | Every keystroke in the search input (`onChangeText={setNewPlace}`) | **Draft** text — what the user is typing, unconfirmed |
| `place` | `""` | On Search button tap (`submitNewPlace`) | **Committed** search query — actually sent to the Geocoding API via `useEffect([place])` |
| `places` | `[]` | When Geocoding API returns; cleared on select (`handleSelectedPlace`) | Search results to render as `Places` |
| `showSearch` | `false` | Toggled by search icon (`setShowSearch(s => !s)`) | Whether the search input row is visible |
| `selectedPlace` | `null` | Set by location lookup (mount), by `handleSelectedPlace` (tap result), by `openSaved` (tap saved) | **The place whose weather is currently shown** — drives the forecast fetch effect |
| `placeWeather` | `{ current: null, hourly: null, daily: null }` | When Forecast API returns (`setPlaceWeather({...})`) | Decoded Open-Meteo response, split into 3 parts for the 3 components |
| `savedPlaces` | `[]` | Loaded on mount (`getSavedPlaces`), toggled by bookmark (`toggleSaved`), removed by X (`removeSaved`) | Bookmarked cities (persisted via AsyncStorage) |
| `tab` | `'home'` | Tab bar tap (`setTab('home' \| 'saved')`) | Which screen is visible: `'home'` (weather) or `'saved'` (list) |

> **Why two states for search text: `newPlace` (draft) vs `place` (committed)?** This is the classic **draft vs. committed** pattern. Typing (`newPlace`) shouldn't spam the Geocoding API on every keystroke. Only when the user taps **Search** (`submitNewPlace`) does `newPlace` become `place`, which triggers the effect exactly once. If we wired the API directly to `newPlace` with `useEffect([newPlace])`, every keystroke would fire a network request. (A fancier app would debounce `place` — but the explicit Search button is simpler and clearer.)

> **Why `placeWeather` is `{ current: null, hourly: null, daily: null }` initially?** So `placeWeather.current` is `null` (not `undefined` — the JSX guard `{placeWeather.current && <Current/>}` needs a falsy value), and the three components can check `if (!weather) return null;` until data arrives. It's also a three-field object because the Forecast API returns a single response with exactly these three sections, and `App` splits them so each component gets only what it needs.

> **Why `selectedPlace` starts at `null`?** So the two effects (`getUserLocation` on mount, forecast fetch on `selectedPlace`) can distinguish "not yet known" from a real place. Guards `if (selectedPlace === null) return;` prevent fetching weather with `undefined` coords. Title shows `?? 'Loading'` until it's set (§5.8).

### 5.4 Event handlers (lines 45–56)

#### `submitNewPlace`

```js
const submitNewPlace = () => {
  setPlace(newPlace)
  setNewPlace("")
  setShowSearch(false)
}
```

Called when the **Search** `<Button>` is tapped (`onPress={submitNewPlace}` in JSX). Copies draft → committed, clears the input, hides the search box. The committed `place` change then triggers the Geocoding effect (§5.5).

**Why `onPress={submitNewPlace}` (not `onPress={() => submitNewPlace()}`)?** Because `submitNewPlace` takes **no arguments**, and `onPress` passes an *event* argument. `submitNewPlace` simply ignores the extra argument — safe. See §11.1 for the exhaustive rule: pass the reference when the handler takes no args or takes the *event* arg; wrap in an arrow when you need to pass *custom* args. Both are correct here; the codebase uses the reference form for argument-free handlers for conciseness.

#### `handleSelectedPlace`

```js
const handleSelectedPlace = (place) => {
  setSelectedPlace(place)
  setShowSearch(false)
  setPlaces([])
  setPlace("")
}
```

Called by `Places` (`onSelect={handleSelectedPlace}` in `App`'s JSX → `onSelect(place)` in `Places`'s `onPress`).

- Sets the **canonical current place** → triggers forecast fetch effect.
- Clears search UI state (`setShowSearch(false)`, `setPlaces([])`, `setPlace("")`) so the search disappears and results don't linger behind the new weather.
- **Why `setPlace("")`?** Prevents the Geocoding effect from keeping old results around, and makes "no pending search" explicit. It also avoids the effect re-firing with a stale query.
- **Parameter shadowing:** The argument is *also* named `place`, shadowing the state `place`. This works (local variable wins inside the function) but would be clearer as `(selectedPlace)` or `(p)`. This is legal but mildly confusing — watch for it in code review.

### 5.5 `useEffect` #1 — Load saved places on mount (lines 58–60)

```js
useEffect(() => {
  getSavedPlaces().then(setSavedPlaces);
}, []);
```

- `[]` = **run once on mount**. On first render, React paints the screen, then runs this effect.
- `getSavedPlaces()` (from `storage.js`) reads AsyncStorage and returns a Promise of an array.
- `.then(setSavedPlaces)` — passes the resolved array to the state setter. This is the Promise version of `setSavedPlaces(await getSavedPlaces())`.
- **Why load saved places at all on mount?** So the bookmark icon (`isSaved`) and Saved tab are correct immediately, even before fetching weather.

**Why not `const load = async () => setSavedPlaces(await getSavedPlaces()); load();`?** Both work. The `.then()` one-liner is shorter. The async-function-inside-effect idiom is required in the other effects because they need *sequential* awaits (e.g. location → reverse geocode). See §11.4.

> **No cleanup needed here:** The Promise resolves once. No timers to clear, no subscriptions to unsubscribe. If you added `setInterval`, you'd return a cleanup function: `return () => clearInterval(timer);`

### 5.6 `useEffect` #2 — Get user's location on mount (lines 62–100)

```js
useEffect(() => {
  const getUserLocation = async () => {
    try {
      const { status } = await Location.requestForegroundPermissionsAsync();
      if (status !== 'granted') {
        console.log("Permission denied");
        return;
      }

      const location = await Location.getCurrentPositionAsync({
        accuracy: Location.Accuracy.Balanced,
      });

      const { latitude, longitude } = location.coords;

      const [address] = await Location.reverseGeocodeAsync({
        latitude,
        longitude,
      });

      setSelectedPlace(current => current ?? {
        id: 'current-location',
        name: address?.city || address?.district ||
              address?.region || 'Current location',
        admin1: address?.region || '',
        country: address?.country || '',
        latitude,
        longitude,
      });
    } catch (error) {
      console.log('Could not get location:', error);
    }
  };

  if (selectedPlace === null) {
    getUserLocation();
    console.log(selectedPlace)
  }
}, [])
```

**What it does (mount only, `[]`):** Asks permission → gets GPS coords → reverse-geocodes coords to city name → sets `selectedPlace` (which triggers the weather fetch effect).

**Why each piece:**

1. **Permission first, before GPS.** On both iOS and Android, calling `getCurrentPositionAsync()` without permission throws or rejects. We check `status !== 'granted'` and bail early. The `console.log` is the only feedback — no toast/UI error. (Graceful degradation is intentional, but see §12 for UX improvement.)
2. **`accuracy: Location.Accuracy.Balanced`** — the *right* choice for a weather app. `Balanced` uses network + Wi-Fi towers — fast and battery-light. `High`/`Highest` would use GPS satellites (accurate to meters but slow + battery-hungry + often unavailable indoors). For weather, city-level is sufficient.
3. **`reverseGeocodeAsync` → `address` object** — `expo-location` converts lat/lng to `{ city, district, region, country, ... }`. Fields can be `null` depending on the geocoder backend and locale, hence the fallback chain:
   ```js
   address?.city || address?.district || address?.region || 'Current location'
   ```
   `?.` = optional chaining ("if `address` is null/undefined, don't throw, just yield `undefined`"). `||` = fallback. This reads: "try city, then district, then region, then the literal `'Current location'`." The title then shows a sensible name regardless of what the geocoder returned.
4. **`setSelectedPlace(current => current ?? {...})` — functional update with `??` guard.** `current` is the *latest* `selectedPlace` at update time. If it's already set (user tapped a search result *before* the slow location lookup finished, or StrictMode double-invoked the effect), `??` keeps it (`current ?? fallback` = "keep `current` if non-null, else use fallback"). If `selectedPlace` is still `null`, it becomes the current-location object. This prevents the location effect from **overwriting the user's explicit choice** with their GPS location. It's a race-condition guard.
   - `id: 'current-location'` — synthetic ID since GPS location has no Open-Meteo geocoding ID. It's never used as a `key` in this app (only search results and saved places use keys), but it keeps the shape consistent.
5. **`if (selectedPlace === null)` guard.** `[]` means "run once," but in React 19 StrictMode dev builds, effects can run twice in dev (mount → unmount → remount) to surface bugs. The guard makes `getUserLocation` idempotent: if `selectedPlace` is already set, don't re-request location. It also documents intent. (In production the guard is mostly belt-and-suspenders.)
6. **`try/catch` + `console.log`** — location can fail for dozens of reasons (emulator has no GPS, denied permission, network down). The catch prevents an unhandled rejection from crashing the app. The user just sees `Loading` until they search manually.

> **Stale closure note:** This effect captures `selectedPlace` from the *first render* where it's `null`. That's fine because the guard is `=== null` and the functional update `current ?? ...` always reads the latest value. If the effect *read* `selectedPlace` directly (`if (selectedPlace === null)` was the *only* check, without the functional `current ??`), the second-run closure would be stale. Good example of why functional setters exist (§2.5).

### 5.7 `useEffect` #3 — Search cities via Geocoding API (lines 102–112)

```js
useEffect(() => {
  if (place === "") return;

  const getPlaces = async (place) => {
    const data = await fetch(`https://geocoding-api.open-meteo.com/v1/search?name=${encodeURIComponent(place)}&count=5&language=en&format=json`)
    const places = await data.json()
    setPlaces(places.results || []);
  }

  getPlaces(place);
}, [place])
```

**What it does:** When `place` (committed search) changes, hits the **Open-Meteo Geocoding API** and sets `places` to the results. `Places` renders them.

**Details:**

- `[place]` dep = "re-run when the committed search string changes." Typing doesn't trigger this because typing only changes `newPlace` (draft), not `place`. Only the Search button commits.
- `if (place === "") return;` — don't hit the API for an empty query (initial state, or after `handleSelectedPlace` clears `place` to `""`).
- `encodeURIComponent(place)` — **critical:** user input may contain spaces, accents, `&`, etc. Without encoding, `fetch` URL would break or be injectable. Always encode user input in URLs.
- `count=5` — top 5 results. API returns `results` sorted by relevance.
- `places.results || []` — if the API finds nothing, `results` is `undefined`. `|| []` normalizes to an empty array so `.map` is always safe.
- **The inner `async function getPlaces(place)` idiom:** `useEffect` callbacks cannot be `async` *themselves* because React expects the effect to return `undefined` or a *cleanup function*. Returning a Promise (`async () => {...}`) would make React think the Promise is a cleanup function → bug. The workaround is define an inner async function and call it: `const getPlaces = async () => {...}; getPlaces();`. This is idiomatic in modern React. (React 19 is adding `use()` for data fetching, but it's not needed here.)
- **Parameter shadowing again:** `getPlaces = async (place) => {...}` shadows outer `place` with its own argument. They're equal at call time (`getPlaces(place)`), so it works, but shadowing is a smell — `getPlaces = async (query) => {...}` would be clearer.

> **No cleanup / cancellation:** If the user taps Search twice quickly, the first `fetch` may resolve *after* the second, overwriting correct results with stale ones. This codebase does not cancel in-flight fetches (no `AbortController`). For ≤5 results with a Search *button* (not keystroke search), the window is small, but adding `AbortController` is a good future improvement (§13).

### 5.8 `useEffect` #4 — Fetch weather forecast (lines 114–146)

```js
useEffect(() => {
  if (selectedPlace === null) return;

  const lat = selectedPlace.latitude;
  const long = selectedPlace.longitude;

  const url = "https://api.open-meteo.com/v1/forecast";
  const params = {
    latitude: lat,
    longitude: long,
    daily: ["weather_code", "temperature_2m_max", "temperature_2m_min", "precipitation_probability_max"],
    hourly: ["temperature_2m", "weather_code"],
    current: ["temperature_2m", "relative_humidity_2m", "apparent_temperature", "precipitation", "weather_code", "wind_speed_10m"],
    timezone: "auto",
  };

  const getPlaceData = async () => {
    const responses = await fetchWeatherApi(url, params);
    const response = responses[0];

    const current = response.current();
    const hourly = response.hourly();
    const daily = response.daily();
    setPlaceWeather({
      current: current,
      hourly: hourly,
      daily: daily
    });
  }

  getPlaceData();
}, [selectedPlace])
```

**What it does:** Whenever `selectedPlace` changes (mount-lookup, search tap, saved tap), fetch the forecast for its lat/lng and split into `current`/`hourly`/`daily`.

**Why this matters — the Open-Meteo SDK is *not* plain JSON:**

The `openmeteo` npm package (`fetchWeatherApi`) wraps the raw HTTP call and decodes the binary response into typed `Variable` objects. The API returns a *compact binary buffer*, not JSON. The SDK exposes:

- `response.current()` → object with `.variables(i)` → each variable has `.value()` (single float, e.g. "now" temperature).
- `response.hourly()` / `response.daily()` → objects with `.variables(i).valuesArray()` (Float32Array/typed array of values over time), plus `.time()` (start timestamp) and `.interval()` (seconds between points).

**The `params` array order is the contract:**

```js
current: ["temperature_2m", "relative_humidity_2m", "apparent_temperature", "precipitation", "weather_code", "wind_speed_10m"]
//            ^ variables(0)          ^ variables(1)                 ^ variables(2)                    ^ variables(3)   ^ variables(4)    ^ variables(5)
```

`components/Current.js` reads them *positionally*:

```js
const [ temperature, humidity, apparentTemperature, precipitation, weatherCode, windSpeed ] = values;
```

If you reorder `params.current`, `Current.js` reads the *wrong* values (e.g. shows wind as temperature) with no error. **This positional coupling is fragile** — see §12. A better SDK would expose named properties, but `openmeteo` is positional. The comments in this README are your map.

Same for hourly (`[temperature_2m, weather_code]`) and daily (`[weather_code, temperature_2m_max, temperature_2m_min, precipitation_probability_max]`).

**Other details:**

- `timezone: "auto"` — the API returns timestamps in the *location's* timezone, not the user's phone timezone. `Hourly.js` then renders them in that timezone.
- `if (selectedPlace === null) return;` — don't fetch with `undefined` lat/lng.
- `responses[0]` — `fetchWeatherApi` returns an *array* of responses (supports batch requests). We only request one location, so `[0]`.
- **No loading/error state:** While fetching, old weather stays visible (or blank on first load). No spinner, no error toast. Acceptable for MVP; see §13 for improvements.

### 5.9 Bookmark toggle & saved navigation (lines 149–167)

```js
const isSaved = !!selectedPlace && savedPlaces.some(
  (p) => p.latitude === selectedPlace.latitude && p.longitude === selectedPlace.longitude
);

const toggleSaved = async () => {
  if (!selectedPlace) return;
  setSavedPlaces(
    isSaved ? await removePlace(selectedPlace) : await savePlace(selectedPlace)
  );
};

const openSaved = (place) => {
  setSelectedPlace(place);
  setTab('home');
};

const removeSaved = async (place) => {
  setSavedPlaces(await removePlace(place));
};
```

**`isSaved` — derived state (not stored).** Computed on every render from `selectedPlace` + `savedPlaces`. **Why derived, not `useState`?** Because `isSaved` is a *function* of two other states; storing it separately creates a synchronization bug risk (if `savedPlaces` changes, `isSaved` is stale until you remember to update it). Deriving means it's *always* correct. This is a general React principle: **don't store what you can compute.**

- `!!selectedPlace` — converts `selectedPlace` to a boolean (`false` if `null`, `true` if object) so `isSaved` is `true/false`, not `null/object`. This also short-circuits: if `selectedPlace` is null, `some()` never runs and `isSaved` is `false`.
- `.some((p) => p.latitude === ... && p.longitude === ...)` — **identity by coordinates, not by `id`.** Why? Because `id` differs between data sources: geocoding results have Open-Meteo `id`s, GPS location has `'current-location'`, saved places (from `storage.js`) keep only `{name, latitude, longitude, admin1, country}` — *no `id`* (see §6). Lat/lng is the only field present on *every* representation. This matches `storage.js`'s `samePlace`. The cost: two *nearby* cities with identical rounded coords are treated as the same (practically impossible with full-precision floats).
- Strict `===` float comparison is fine here because saved coords are *copied* from the same object that `selectedPlace` holds (same float bits), not recomputed.

**`toggleSaved` — async state update.**

- `async` because `savePlace`/`removePlace` (AsyncStorage) are async and return the *new array*.
- The ternary: `isSaved ? remove : save`. The storage functions return the updated array; `setSavedPlaces(await ...)` applies it *atomically* (single update). This avoids the classic race: "read `savedPlaces`, modify local copy, write back" — which breaks under concurrent taps.
- `if (!selectedPlace) return;` — can't bookmark "nothing" (e.g. user taps bookmark before location resolves while title is `Loading`).

**`openSaved` — cross-tab navigation.**

```js
const openSaved = (place) => {
  setSelectedPlace(place);
  setTab('home');
};
```

Tapping a saved row → set the selected place (triggers forecast effect) **and** switch tab to `'home'`. Two state updates in one handler. React batches them into a single re-render (both apply before next paint), so the user sees the weather screen directly, not "the saved list with a different selection behind it."

**`removeSaved` — X button on saved row.** Same `await removePlace(place)` → `setSavedPlaces(...)` pattern.

### 5.10 JSX render output (lines 169–233)

```jsx
return (
  <View style={styles.root}>
    <StatusBar style="auto" />
    {tab === 'home' ? (
      <ScrollView style={styles.container}>
        {/* header, search, Places, Current, Hourly, Daily */}
      </ScrollView>
    ) : (
      <Saved places={savedPlaces} onSelect={openSaved} onRemove={removeSaved} />
    )}

    <View style={styles.tabBar}>
      {/* Today / Saved tabs */}
    </View>
  </View>
);
```

**Tree structure:**

```
<View root (white background, flex:1)>
├── ScrollView (home tab only)
│   ├── View header (city name + bookmark/search buttons)
│   ├── View searchContainer — {showSearch && ...}
│   ├── <Places> → array of <Pressable> search results
│   ├── <Current weather={placeWeather.current} />
│   ├── <Hourly  weather={placeWeather.hourly} />
│   └── <Daily   weather={placeWeather.daily} />
├── <Saved ... /> — saved tab only
└── View tabBar (always visible)
    ├── Pressable "Today"
    └── Pressable "Saved"
```

**Important details:**

1. **`tab === 'home' ? <ScrollView> : <Saved/>`** — ternary conditional rendering (§2.10). Only one is mounted at a time. Switching tabs *unmounts* the other. On `'home'`, this means the `ScrollView` scroll position resets when you return from Saved. Acceptable, but if you wanted to preserve scroll, you'd keep both mounted and hide one with `display: 'none'`.
2. **`{showSearch && (<View>...)}`** — search box shows/hides by boolean.
3. **`{placeWeather.current && <Current .../>}`** — the guard pattern: `placeWeather.current` is `null` initially → renders `null` → nothing. Once the forecast arrives, it renders the component. Same for hourly/daily. This is why `placeWeather` starts as `{ current: null, hourly: null, daily: null }` (not `{}` — `placeWeather.current` on `{}` is `undefined`, which also renders nothing, but `{ current: null }` is more explicit and lets the child destructure safely).
4. **`selectedPlace?.name ?? 'Loading'`** — `?.` (optional chain) + `??` (nullish coalescing): "If `selectedPlace` is null/undefined, show `'Loading'`, else show its `.name`." This is why the title doesn't crash before location resolves.
5. **Duplicate `<StatusBar style="auto" />`** at line 171 and line 186. Harmless but redundant — the second one inside the `ScrollView` does nothing. Probably a copy-paste artifact. See §12.
6. **Nested ScrollViews:** The outer `ScrollView` is vertical; `Hourly` and `Daily` contain *horizontal* `ScrollView`s. RN allows nested scroll views with different directions — the inner horizontal scroll traps horizontal drags, the outer handles vertical. This is the intended UX (cards scroll sideways, page scrolls up/down). See §10 for how to do this correctly.

### 5.11 The tab bar (lines 221–230)

```jsx
<View style={styles.tabBar}>
  <Pressable style={styles.tab} onPress={() => setTab('home')}>
    <Ionicons name="cloud-outline" size={24} color={tab === 'home' ? '#111827' : '#9CA3AF'} />
    <Text style={[styles.tabLabel, { color: tab === 'home' ? '#111827' : '#9CA3AF' }]}>Today</Text>
  </Pressable>
  <Pressable style={styles.tab} onPress={() => setTab('saved')}>
    <Ionicons name="location-outline" size={24} color={tab === 'saved' ? '#111827' : '#9CA3AF'} />
    <Text style={[styles.tabLabel, { color: tab === 'saved' ? '#111827' : '#9CA3AF' }]}>Saved</Text>
  </Pressable>
</View>
```

- `onPress={() => setTab('home')}` — **arrow wrapper required** here (see §11.1). `setTab` needs the *string* `'home'`, not the press event. `onPress={setTab}` would pass the *event object* as the new tab value (`{ type: 'press', ... }`), so `tab === 'home'` would never be true and the UI would break silently. This is the most common `onPress` bug in React.
- **Active/inactive color ternary** `tab === 'home' ? '#111827' : '#9CA3AF'` — dark for active, gray for inactive. Applied to both icon and label. `color={...}` on `Ionicons` and `style={{ color: ... }}` on `Text` are the two ways to set color in RN (different APIs).
- `style={[styles.tabLabel, { color: ... }]}` — **array style** (§2.12): base style first, conditional override second.

### 5.12 Styles in `App.js` (lines 236–303)

`StyleSheet.create` defines all styles once. Highlights:

| Style | Purpose |
|---|---|
| `root: { flex: 1, backgroundColor: '#fff' }` | Full-screen white background. `flex: 1` = "fill all available space" — needed so the tab bar sticks to the bottom and content fills the screen. |
| `container: { flex: 1 }` | ScrollView fills the screen. |
| `header: { flexDirection: 'row', justifyContent: 'space-between' }` | City name left, buttons right (flex row with space between). |
| `iconButton: { width: 44, height: 44, borderRadius: 22, backgroundColor: '#F3F4F6' }` | Circular button (44×44, radius 22 = half width). |
| `tabBar: { flexDirection: 'row', height: 72, borderTopWidth: 1, borderTopColor: '#F3F4F6' }` | Bottom nav bar with a top divider. |
| `tab: { flex: 1, alignItems: 'center' }` | Each tab takes equal half of the bar. |

> **No media queries / responsive breakpoints.** RN layout is *flex-driven* and phone-size-agnostic. `flex: 1` handles different screen sizes. There's no `min-width` sorting like CSS — `gap`, `flex`, `justifyContent`, `alignItems` do the work.

---

## 6. `storage.js` — Saved places

```js
import AsyncStorage from '@react-native-async-storage/async-storage';

const SAVED_PLACES_KEY = '@saved-places';

const samePlace = (a, b) =>
  a.latitude === b.latitude && a.longitude === b.longitude;

export const getSavedPlaces = async () => {
  const raw = await AsyncStorage.getItem(SAVED_PLACES_KEY);
  return raw ? JSON.parse(raw) : [];
};

export const savePlace = async (place) => {
  const { name, latitude, longitude, admin1, country } = place;
  const places = await getSavedPlaces();
  if (places.some((p) => samePlace(p, place))) return places;
  const updated = [...places, { name, latitude, longitude, admin1, country }];
  await AsyncStorage.setItem(SAVED_PLACES_KEY, JSON.stringify(updated));
  return updated;
};

export const removePlace = async (place) => {
  const places = await getSavedPlaces();
  const updated = places.filter((p) => !samePlace(p, place));
  await AsyncStorage.setItem(SAVED_PLACES_KEY, JSON.stringify(updated));
  return updated;
};
```

**Why AsyncStorage?** React Native has no `localStorage`. `AsyncStorage` (from `@react-native-async-storage/async-storage`, 2.2.0) is the community-standard key-value persistent store (AsyncStorage is *not* the Redux middleware; it's the plain KV store). It's backed by SQLite (Android), LevelDB (iOS), IndexedDB (web). All operations are async (return Promises) and **values are strings only** — hence `JSON.stringify` / `JSON.parse` everywhere.

**Why each function returns the updated array:** `App` does `setSavedPlaces(await savePlace(place))`. This avoids a second `getSavedPlaces()` round-trip and guarantees `savedPlaces` state == persisted state atomically. Storage functions are pure async helpers with no React in them — testable, reusable.

**Why `samePlace` compares lat/lng, not `id`:** Saved entries deliberately *drop* `id` (see `savePlace`: only `{ name, latitude, longitude, admin1, country }`). Why drop `id`? Because `id` differs by source (Geocoding API id vs synthetic `'current-location'`). Storing only display fields + coords makes saved places **source-agnostic** and smaller. Lat/lng is the identity. (Trade-off: if the user moves the same city slightly, it's a different entry. Irrelevant in practice.)

**Why `[...places, newPlace]` (spread) and `.filter(...)`:** Immutability. React detects changes by *reference*, not deep equality. `places.push(newPlace); setSavedPlaces(places)` mutates in place — `places` is still the same array reference → React may bail out and not re-render. `[...places, newPlace]` creates a *new* array with all old items + the new one. `.filter()` always returns a new array. This is why you see `.map`, `.filter`, `.slice`, spread *everywhere* in React — they're the immutable update toolkit.

**Concurrency note:** `getSavedPlaces()` → mutate → `setItem()` is read-modify-write. Two rapid `toggleSaved` taps could race (both read same array, second write clobbers first). The app lives with this; a real app would serialize writes with a queue or move to SQLite with transactions.

---

## 7. `components/*` — Presentational components

All five components are **dumb** (no hooks, no network, no state) except for the one exception — none of them use `useState`/`useEffect` at all. They take props, render JSX. That's deliberate: `App` owns the complexity.

### 7.1 `WeatherIcon.js` — WMO code → icon + color

```js
const getMeta = (code) => {
  if (code === 0) return { icon: 'sunny', color: '#F59E0B' };
  if (code <= 3) return { icon: 'partly-sunny', color: '#F59E0B' };
  if (code <= 48) return { icon: 'cloud', color: '#64748B' };
  // ... etc
  return { icon: 'thunderstorm', color: '#6366F1' };
};

const WeatherIcon = ({ code, size = 56 }) => {
  const meta = getMeta(code);
  return <Ionicons name={meta.icon} size={size} color={meta.color} />;
};
export default WeatherIcon;
```

- **WMO weather codes** (World Meteorological Organization standard, used by Open-Meteo): `0`=clear, `1–3`=cloudy, `45/48`=fog, `51–57`=drizzle, `61–67`=rain, `71–77`=snow, `80–82`=rain showers, `85–86`=snow showers, `95/96/99`=thunderstorm.
- `getMeta` uses **range `if`s** (`code <= 3`, `code <= 48`, ...) — a compact cascade. Because Open-Meteo codes are sparse (not every integer), ranges map to icon categories. The fallback `return { icon: 'thunderstorm', ... }` catches `95+`.
- **`size = 56` default parameter** — JavaScript default args mean `code`-only usage still works. `Current.js` passes `size={90}`, `Hourly`/`Daily` pass `28`/`30`.
- **Pure function, no props drilling beyond `code`.** Used in 3 places. If you wanted to add a new condition (e.g. snow → blue sun), you'd edit here only.

### 7.2 `Current.js` — "Now" weather

```jsx
const Current = ({ weather }) => {
  if (!weather) return null;

  const values = Array.from({ length: 6 }, (_, i) => weather.variables(i).value());

  const [ temperature, humidity, apparentTemperature, precipitation, weatherCode, windSpeed ] = values;

  const weatherDescription = weatherDescriptions[weatherCode] || "Unknown";

  return (
    <View style={styles.container}>
      <View style={styles.main}>
        <WeatherIcon code={weatherCode} size={90} />
        <Text style={styles.temperature}>{Math.round(temperature)}°C</Text>
        <Text style={styles.description}>{weatherDescription}</Text>
        <Text style={styles.feelsLike}>Feels like {Math.round(apparentTemperature)}°</Text>
      </View>

      <View style={styles.metrics}>
        <Metric icon="water-outline" value={`${Math.round(humidity)}%`} label="Humidity" />
        <Metric icon="speedometer-outline" value={`${Math.round(windSpeed)} km/h`} label="Wind" />
        <Metric icon="rainy-outline" value={`${precipitation.toFixed(1)} mm`} label="Rain" last />
      </View>
    </View>
  );
};
```

**Positional unpacking (the SDK contract from §5.8):**

- `weather.variables(i).value()` — for `current`, each variable is a *single* value (temp now, humidity now, ...). `Array.from({ length: 6 }, (_, i) => ...)` generates `[variables(0).value(), variables(1).value(), ..., variables(5).value()]`.
- The destructuring maps indices → names **in the exact order of `App.js`'s `params.current` array**. If `App.js` reorders, `Current.js` silently shows wrong data. **When changing the API params, change this destructure to match.**
- `weatherDescriptions[weatherCode]` — WMO code → English string. `|| "Unknown"` fallback for unmapped codes.

**`Metric` sub-component:**

```jsx
const Metric = ({ icon, value, label, last }) => (
  <View style={[styles.metric, last && { borderRightWidth: 0 }]}>
    <Ionicons name={icon} size={20} color="#9CA3AF" />
    <Text style={styles.metricValue}>{value}</Text>
    <Text style={styles.metricLabel}>{label}</Text>
  </View>
);
```

- Small reusable stat card. `last && { borderRightWidth: 0 }` removes the divider on the last item (avoids a stray right border). This is the array-style conditional pattern (§2.12) — if `last` is falsy, `last && {...}` evaluates to `false`, and RN ignores falsy entries in style arrays.
- **Why define `Metric` inside the file but outside `Current`?** Same reason as `Places`: reusable, and defined at module level so it's not recreated per render.

**Early return `if (!weather) return null;`** — `Current` can be rendered with `placeWeather.current === null` if `App`'s guard somehow doesn't run, or in tests. Returning `null` = "render nothing." This also protects `weather.variables` from a `TypeError` on `null`.

**Formatting:** `Math.round` for display ("27°C" not "27.4°C"), `.toFixed(1)` for precipitation ("0.0 mm"). Humidity/wind are `Math.round`ed. These are *display* decisions; the raw data remains float.

### 7.3 `Hourly.js` — Next 24 hours, horizontal cards

```jsx
const Hourly = ({ weather }) => {
  if (!weather) return null;

  const values = Array.from({ length: 2 }, (_, i) => weather.variables(i).valuesArray());
  const temperature = values[0];      // Float32Array of temps
  const weatherCode = values[1];      // Int32Array of codes

  const startTime = Number(weather.time());
  const interval = Number(weather.interval());
  const nowHour = Math.floor(Date.now() / 1000 / interval) * interval;

  const times = Array.from(
    { length: temperature.length },
    (_, i) => startTime + i * interval
  );

  return (
    <View style={styles.container}>
      <Text style={styles.heading}>Today</Text>
      <ScrollView horizontal showsHorizontalScrollIndicator={false}>
        {times.slice(0, 24).map((time, i) => (
          <View key={time} style={styles.hourCard}>
            <Text style={styles.time}>
              {time === nowHour ? 'Now' : new Date(time * 1000).toLocaleTimeString('en-US', { hour: 'numeric', hour12: true })}
            </Text>
            <View style={styles.icon}>
              <WeatherIcon code={weatherCode[i]} size={28} />
            </View>
            <Text style={styles.temperature}>{Math.round(temperature[i])}°</Text>
          </View>
        ))}
      </ScrollView>
    </View>
  );
};
```

**Key concepts:**

1. **`.valuesArray()` vs `.value()`:** Hourly/Daily represent *series* (168 hours, 7 days) — each variable is an array-like `Float32Array`. `current` is a *point* — a single float via `.value()`. Same SDK, two methods.
2. **Positional contract again:** `values[0]` = temperature, `values[1]` = weather code, matching `params.hourly = ["temperature_2m", "weather_code"]`.
3. **Time reconstruction:** The API doesn't give you an array of human timestamps; it gives you `time()` (start Unix seconds) + `interval()` (seconds between points, typically 3600 for hourly). So `times[i] = startTime + i * interval`. `Number(...)` casts because `time()` returns a `bigint` (Open-Meteo SDK uses BigInt for precision) — `Number(bigint)` converts it. Lint/typecheck would complain without it.
4. **`nowHour` calculation:** `Math.floor(Date.now()/1000/interval)*interval` rounds "now" (ms → s) down to the nearest hour boundary. If `time === nowHour`, show `"Now"` instead of `"3 PM"`. This is approximate (assumes hourly data starting at midnight), but works for the standard Open-Meteo hourly grid.
5. **`times.slice(0, 24)`** — first 24 hours only. The API returns many more (typically 168 = 7 days × 24h). We only show today.
6. **`key={time}`** — timestamp is unique and stable across renders. Good key.
7. **Index alignment:** `temperature[i]`, `weatherCode[i]`, `times[i]` are *parallel arrays* — index `i` is the same hour across all three. This is why `map((time, i) => ...)` uses `i` in the body: RN maps with `(item, index)`. This is legitimate index usage (unlike keys — here `i` is *not* the key, it's the array-lookup index).
8. **Horizontal `ScrollView`** with `showsHorizontalScrollIndicator={false}` — cards scroll sideways, no scrollbar chrome.

### 7.4 `Daily.js` — 7-day forecast

```jsx
const Daily = ({ weather }) => {
  if (!weather) return null;

  const values = Array.from({ length: 4 }, (_, i) => weather.variables(i).valuesArray());
  const [ weatherCode, maxTemp, minTemp, precipitationProbability ] = values;

  const dates = Array.from(
    { length: 7 },
    (_, i) => Number(weather.time()) + i * Number(weather.interval())
  );

  return (
    <View style={styles.container}>
      <Text style={styles.heading}>7 Day Forecast</Text>
      <ScrollView horizontal showsHorizontalScrollIndicator={false}>
        {dates.map((date, i) => (
          <View key={date} style={styles.dayCard}>
            <WeatherIcon code={weatherCode[i]} size={30} />
            <Text>{new Date(date * 1000).toLocaleDateString('en-US', { weekday: 'long' })}</Text>
            <Text>{weatherDescriptions[weatherCode[i]] || 'Unknown'}</Text>
            <Text>{maxTemp[i].toFixed(1)} / {minTemp[i].toFixed(1)}°C</Text>
            <Text>Rain chance: {precipitationProbability[i]}%</Text>
          </View>
        ))}
      </ScrollView>
    </View>
  );
};
```

- **`values` destructure maps to `params.daily = ["weather_code", "temperature_2m_max", "temperature_2m_min", "precipitation_probability_max"]`** — again positional. Note the order here is *weather code first* (daily differs from hourly which has temp first). That's why the destructure lists `weatherCode` first.
- `dates`: same reconstruct-from-`time()`+`interval()` trick (interval = 86400 for daily).
- `new Date(date * 1000)` — API gives **seconds**; JS `Date` wants **milliseconds**. `* 1000` converts. `toLocaleDateString('en-US', { weekday: 'long' })` → `"Monday"`, etc.
- `key={date}` — timestamp key, same as Hourly.

> **Dead code in this file:** lines 57–60 compute `new Date(dates[0]*1000).toLocaleDateString(...)` and discard the result. And `styles.dayCard` is defined *twice* (the second definition wins; see §12). Neither breaks the app, but they're copy-paste artifacts worth cleaning up.

### 7.5 `Saved.js` — Saved places screen

```jsx
const Saved = ({ places, onSelect, onRemove }) => (
  <ScrollView contentContainerStyle={styles.list}>
    <Text style={styles.title}>Saved places</Text>

    {places.length === 0 ? (
      <View style={styles.empty}> ... </View>
    ) : (
      places.map((place) => (
        <View key={`${place.latitude}-${place.longitude}`} style={styles.row}>
          <Pressable style={styles.info} onPress={() => onSelect(place)}>
            <Text style={styles.name}>{place.name}</Text>
            <Text style={styles.region}>{place.admin1 || place.country}</Text>
          </Pressable>
          <Pressable style={styles.remove} onPress={() => onRemove(place)}>
            <Ionicons name="close" size={21} color="#9CA3AF" />
          </Pressable>
        </View>
      ))
    )}
  </ScrollView>
);
```

**Patterns:**

1. **Props are `{ places, onSelect, onRemove }`** — `places: Place[]`, `onSelect: (place) => void`, `onRemove: (place) => void`. `App` passes `openSaved` and `removeSaved` as the callbacks (§5.9).
2. **`places.length === 0 ? empty : list`** — ternary for empty-state UI. Both branches are full JSX.
3. **`onPress={() => onSelect(place)}`** — same closure-per-row pattern as `Places` (§5.2). Each row needs *its own* `place`. `onPress={onSelect}` would pass the press event instead of the place.
4. **`key={\`${place.latitude}-${place.longitude}\`}`** — template literal builds a coordinate key. Necessary because saved objects have no `id` (§6). Better than `key={place.name}` (names can duplicate or change) and better than index.
5. **`admin1 || place.country`** — if `admin1` (region/state) is empty string, show `country` instead. Reuses the `||` fallback idiom from `App.js`'s location name chain.
6. **`contentContainerStyle` vs `style` on ScrollView:** `style` styles the scrollable viewport; `contentContainerStyle` styles the *content* inside. `list: { padding: 20 }` needs to apply to the content (so it scrolls with padding), hence `contentContainerStyle`. Using `style={{ padding: 20 }}` would add padding to the outer container but not correctly pad scrolled content. Subtle but correct as written.

---

## 8. Data flow end-to-end

### 8.1 Sequence diagram (text)

```
App mounts
  │
  ├── useEffect([]) → getSavedPlaces() → setSavedPlaces([...])
  │
  ├── useEffect([]) → getUserLocation()
  │     ├── requestForegroundPermissionsAsync()
  │     ├── getCurrentPositionAsync() → { latitude, longitude }
  │     ├── reverseGeocodeAsync({ latitude, longitude }) → address
  │     └── setSelectedPlace(current => current ?? { id:'current-location', ...coords })
  │
  └── useEffect([selectedPlace]) → fetchWeatherApi(url, params)    ← triggered by setSelectedPlace
        └── setPlaceWeather({ current, hourly, daily })
              ├── <Current weather={current} />   → big temp, metrics
              ├── <Hourly  weather={hourly} />    → 24h horizontal cards
              └── <Daily   weather={daily} />     → 7d horizontal cards

User taps search icon → setShowSearch(s => !s) → search input appears
User types → onChangeText={setNewPlace} → newPlace updates (draft)
User taps Search → submitNewPlace() → setPlace(newPlace), setNewPlace(""), setShowSearch(false)
  │
  └── useEffect([place]) → fetch Geocoding API → setPlaces([...])
        └── <Places places={places} onSelect={handleSelectedPlace} />
              │ user taps result → onPress={() => onSelect(place)}
              └── handleSelectedPlace(place)
                    ├── setSelectedPlace(place)
                    ├── setShowSearch(false), setPlaces([]), setPlace("")
                    └── useEffect([selectedPlace]) → fetchWeatherApi() → new weather (same as above)

User taps bookmark → toggleSaved()
  ├── isSaved ? removePlace(selectedPlace) : savePlace(selectedPlace)   (AsyncStorage)
  └── setSavedPlaces(newArray) → bookmark icon flips, Saved tab updates

User taps Saved tab → setTab('saved') → <Saved places={...} onSelect={openSaved} onRemove={removeSaved} />
  ├── taps a saved row → openSaved(place) → setSelectedPlace(place) + setTab('home') → weather updates
  └── taps X → removeSaved(place) → removePlace(place) → setSavedPlaces(newArray)
```

### 8.2 One-way data flow guarantee

Data only flows **down** as props (`App` → `Current`/`Places`/`Saved`). Events flow **up** as callbacks (`onSelect`, `onRemove`, `onPress`). This is the **unidirectional data flow** principle. It means:

- At any moment, the screen is determined entirely by `App`'s 7 state variables.
- Components can't surprise you by mutating global state or keeping their own copies of the same data (the classic "two sources of truth" bug).
- To debug: find which state variable is wrong. Log it in `App`. The children are innocent.

---

## 9. External APIs

### 9.1 Open-Meteo Geocoding API (search)

```
GET https://geocoding-api.open-meteo.com/v1/search?name={query}&count=5&language=en&format=json
→ { results: [ { id, name, latitude, longitude, country, admin1, country_id, ... }, ... ] }
```

- Free, no API key, CORS-friendly.
- `name` = city name, `admin1` = region/state, `country` = country, `latitude`/`longitude` = coords.
- Consumed in `App.js` `useEffect([place])` via plain `fetch` + `encodeURIComponent`.

### 9.2 Open-Meteo Forecast API (weather)

```
POST/GET https://api.open-meteo.com/v1/forecast?latitude={lat}&longitude={lng}
  &daily=weather_code,temperature_2m_max,temperature_2m_min,precipitation_probability_max
  &hourly=temperature_2m,weather_code
  &current=temperature_2m,relative_humidity_2m,apparent_temperature,precipitation,weather_code,wind_speed_10m
  &timezone=auto
→ binary buffer (not JSON)
```

- Consumed via the **`openmeteo`** npm SDK's `fetchWeatherApi`, which handles the binary decoding and exposes `.current()`, `.hourly()`, `.daily()` with positional `.variables(i)`.
- `timezone: "auto"` returns times in the *queried location's* timezone.
- **Rate limits:** Open-Meteo is free but not unlimited; typical quotas are generous for small apps. No key to rotate.

### 9.3 `expo-location`

| Function | What it does | Notes |
|---|---|---|
| `requestForegroundPermissionsAsync()` | OS dialog | Returns `{ status: 'granted' \| 'denied' }`. Must precede GPS. |
| `getCurrentPositionAsync({ accuracy })` | Returns `{ coords: { latitude, longitude, ... } }` | `Accuracy.Balanced` = network/Wi-Fi. |
| `reverseGeocodeAsync({ latitude, longitude })` | Returns `[{ city, district, region, country, ... }]` | Backed by the OS geocoder; fields may be null. |

---

## 10. React Native specifics you must know

### 10.1 RN primitives vs web DOM

| Web (React DOM) | React Native | Notes |
|---|---|---|
| `<div>` | `<View>` | Layout container. No semantics. |
| `<span>`, `<p>`, `Hello` | `<Text>` | **All text must be in `<Text>`.** Bare strings crash. |
| `<input>` | `<TextInput>` | Controlled via `value` + `onChangeText`. |
| `<button>` | `<Button>` (title) or `<Pressable>` | `Button` is simple but not styleable. `Pressable` is styleable; use it for custom buttons. |
| `<a>` | `<Pressable>` + `Linking` or navigation | No URLs in RN. |
| CSS (`style.css`, classNames) | `style={obj}` + `StyleSheet.create` | JS objects only. Numbers = pixels (no units). No `rem`/`%` except `{ flex: 1 }` / `width: '50%'` strings for percentages. |
| `display: flex` default in most contexts | Flexbox everywhere | RN layout is always flex. `flexDirection: 'row'` = horizontal. |
| `margin: 0 auto` centering | `flex: 1` + `alignItems: 'center'` / `justifyContent: 'center'` | The flex idiom. |

### 10.2 `Pressable` vs `Button`

- `<Button title="Search" onPress={submitNewPlace}/>` — native styled button, limited styling (no custom colors/border radius). Fine for simple actions.
- `<Pressable style={...} onPress={...}><Text>...</Text></Pressable>` — fully styleable, custom content. Used everywhere else in this app (search results, tabs, bookmark, saved rows).
- There's also `TouchableOpacity` / `TouchableHighlight` — legacy. `Pressable` is the modern replacement.

### 10.3 Icons

`@expo/vector-icons` provides `Ionicons` — a font glyph set. Usage: `<Ionicons name="sunny" size={28} color="#F59E0B"/>`. `name` must be a valid Ionicons string (see `WeatherIcon.js` + `Current.js` `Metric` usages). No image files needed.

### 10.4 `ScrollView` direction & nesting

- `<ScrollView>` vertical by default (page scroll). `<ScrollView horizontal>` horizontal (card row).
- `App`'s outer `ScrollView` (vertical) contains `Hourly`/`Daily`'s `horizontal` ScrollViews (nested). RN handles this: horizontal drags scroll the inner strip; vertical drags scroll the page. No `nestedScrollEnabled` prop needed for different axes.
- `contentContainerStyle` vs `style` (see §7.5) — styling the *content* of a scroll view vs the *viewport*.

### 10.5 Expo version warning (`AGENTS.md`)

`AGENTS.md` warns: *"Expo ships breaking changes every SDK release. APIs you remember are likely renamed, moved, or removed."* Before using new Expo APIs, check the version in `package.json` (`expo ~58`) and the versioned docs (`https://docs.expo.dev/versions/v58.0.0/`). The APIs used here (`expo-location`, `registerRootComponent`, `StyleSheet`) are stable, so memory is fine for *this* codebase. The warning matters when you add new Expo modules.

---

## 11. Common beginner traps — specifically called out in this codebase

This section is the heart of "why does the code look like this?" — every confusing-looking line, explained.

### 11.1 `onPress={fn}` vs `onPress={() => fn()}` vs `onPress={() => fn(arg)}`

There are **three shapes** in the codebase:

```jsx
// (a) Reference — no args needed, handler ignores the press event:
<Button title="Search" onPress={submitNewPlace} />
<Pressable onPress={toggleSaved}> // toggleSaved() takes no args
<Pressable onPress={() => setTab('home')}> // ← WAIT, this is shape (c)... but see below
```

Hold on — the tab bar uses `onPress={() => setTab('home')}`, not `onPress={...}`. Why not `onPress={setTab}`?

**The rule:**

React **calls** `onPress` with an event object when the user taps:

```js
// React's perspective:
onPress(event) { /* event = { type: 'press', ... } */ }
```

- **`onPress={fn}`** — passes *the function reference* to React. React later calls `fn(event)`. Safe if `fn` takes no args (it ignores the event) or if `fn` *wants* the event. **Dangerous if `fn` expects a different argument:** `onPress={setTab}` → `setTab(event)` → `tab` becomes the event object → `tab === 'home'` is never true → tab bar breaks, no error thrown. Silent bug.
- **`onPress={() => fn(arg)}`** — wraps `fn` in an arrow that *ignores* React's event and calls `fn(arg)` with **your** argument. Use when `fn` needs custom data.
- **`onPress={() => fn()}`** — wrapper that calls `fn` with no args. Equivalent to `onPress={fn}` for no-arg handlers; the codebase uses the reference form for those (`toggleSaved`, `submitNewPlace`) to save noise, and the wrapper form for *every* parameterized call.

**Where each appears in this codebase, and why:**

| Line | Code | Shape | Why |
|---|---|---|---|
| `App.js` 197 | `onPress={submitNewPlace}` | Reference | `submitNewPlace()` takes no args. Event ignored. |
| `App.js` 177 | `onPress={toggleSaved}` | Reference | Same. |
| `App.js` 192 | `onChangeText={setNewPlace}` | Reference | `setNewPlace` takes `(text) => void`. `onChangeText` passes exactly the new string. Signatures match — pass by reference. |
| `App.js` 18 | `onPress={() => onSelect(place)}` | Wrapper + arg | `onSelect` needs `place`, not the event. Wrapper captures `place` from `.map`. |
| `App.js` 180 | `onPress={() => setShowSearch(s => !s)}` | Wrapper + functional update | Needs `!current` + functional form. Wrapper calls `setShowSearch` with the updater function. |
| `App.js` 222–226 | `onPress={() => setTab('home')}` / `('saved')` | Wrapper + arg | `setTab` needs the *string*, not the event. Wrapper supplies it. |
| `Saved.js` 20 | `onPress={() => onSelect(place)}` | Wrapper + arg | Per-row `place`. |
| `Saved.js` 24 | `onPress={() => onRemove(place)}` | Wrapper + arg | Per-row `place`. |
| `App.js` 202 | `<Places onSelect={handleSelectedPlace}>` | Reference (prop) | Passing `handleSelectedPlace` *as a function* to the child. Child calls it with `place`. Not `onSelect={handleSelectedPlace()}` (would call immediately, pass `undefined`). |

**The #1 beginner bug (immediate invocation):**

```jsx
// WRONG — calls setTab('home') DURING RENDER, passes its return value (undefined) to onPress:
<Pressable onPress={setTab('home')}>  // executes immediately! No event involved.

// RIGHT — passes the wrapper; React calls it WHEN TAPPED:
<Pressable onPress={() => setTab('home')}>
```

This bug is silent (no error, `onPress` is `undefined`, tapping does nothing). Code review should check every `onPress={...}` for balanced parens: if `(` appears immediately after the function name with args, it's probably the bug.

### 11.2 Closure capture in `.map`: why each row remembers its own `place`

```jsx
{places.map(place => (
  <Pressable onPress={() => onSelect(place)}>
    <Text>{place.name}</Text>
  </Pressable>
))}
```

This is the **closure-per-iteration** pattern you know from JS. Each `map` callback invocation creates a new scope with its own `place` binding. The `() => onSelect(place)` arrow *closes over* that binding. Tapping row 2 calls `onSelect(row2Place)` — even if `places` changed since render. The binding is frozen per row.

If you wrote it wrong:

```jsx
// WRONG — all rows call onSelect with the LAST place, or with the event:
<Pressable onPress={onSelect}> // onSelect(event) — event is not a place
```

Or if you used a *shared* variable (not a loop variable), every closure would see the final value. `.map(place => ...)` gives each closure its own `place`.

### 11.3 Functional updates: `setShowSearch(s => !s)` vs `setShowSearch(!showSearch)`

```jsx
<Pressable onPress={() => setShowSearch(s => !s)}>
```

`s => !s` receives the **latest queued state**, inverts it, and returns it. `!showSearch` reads the **closure value captured at render time** — stale if state changed since render (e.g. rapid double-tap before re-render, or two `setShowSearch` calls in one event).

Why the functional form wins:

```js
// Two toggles in one handler — functional form? Both run, net zero change:
// Note: React batches these, but the functional updater reads the latest queued value.
// 
setShowSearch(s => !s); // false → true
setShowSearch(s => !s); // true → false  (net: false — correct, two toggles)
setShowSearch(!showSearch); // closure: false → !false = true (twice) → true (wrong!)
```

This codebase uses `s => !s` for `showSearch`, and *doesn't* need it for `setSelectedPlace`'s `current => current ?? ...` — same reasoning (reads latest to avoid overwriting).

**Rule:** If the new value depends on the old value, use the functional form.

### 11.4 Why `useEffect` can't be `async`: the inner-function idiom

```js
// WRONG — React expects undefined or cleanup function, not Promise:
useEffect(async () => { const data = await fetch(...); setData(data); }, []);

// RIGHT — inner async function, called without await:
useEffect(() => {
  const getData = async () => { const data = await fetch(...); setData(data); };
  getData();
}, []);
```

Every `useEffect` in this file uses the inner-function idiom (§5.5–§5.8). If you write `async useEffect`, React treats the returned Promise as a *cleanup function* and throws a confusing error when the effect re-runs. The inner-function pattern avoids this.

### 11.5 Dependency arrays: `[]`, `[place]`, `[selectedPlace]`

| Deps | When does it run? | In this codebase |
|---|---|---|
| `[]` | Once on mount (and StrictMode dev double-run) | Load saved, get location. Each does its work once. |
| `[place]` | On mount + whenever `place` changes | Search. `place === ""` initially → early return → no-op. On Search tap → fetch. |
| `[selectedPlace]` | On mount + whenever `selectedPlace` changes | Weather fetch. `null` initially → early return. Set by location/search/saved → fetch. |
| *(no array)* | After *every* render | **Never used here, and almost never correct.** Would refetch weather every render → infinite loop. |

**Missing-dep trap:** If an effect *reads* `selectedPlace` but deps say `[]`, the closure captures the *initial* `null` forever. Changes to `selectedPlace` won't re-trigger it. The guards + correct deps in this file show the right pattern.

**Extra-dep trap:** Adding a dep that changes every render (e.g. an object created inline) causes the effect to re-run every render. Always dep on *primitive state values*, not derived objects.

### 11.6 `getSavedPlaces().then(setSavedPlaces)` vs `async/await`

Both are valid. The `.then` version:

```js
useEffect(() => {
  getSavedPlaces().then(setSavedPlaces);
}, []);
```

`getSavedPlaces()` returns `Promise<Place[]>`. `.then(setSavedPlaces)` registers `setSavedPlaces` as the success callback. When the Promise resolves, React calls `setSavedPlaces(array)`. Equivalent to:

```js
useEffect(() => {
  const load = async () => setSavedPlaces(await getSavedPlaces());
  load();
}, []);
```

The one-liner is fine for single-await effects. Multi-step effects (location: permission → GPS → geocode) use the async inner function because sequential `await`s need the function body.

### 11.7 Component identity: why `Places` and `Metric` are defined *outside* `App`/`Current`

```js
// GOOD — defined at module level, stable identity across renders:
const Places = ({ places, onSelect }) => { ... };  // hoisted, same function object each render

// App:
const App = () => { ... <Places ... /> ... };
```

If you define a component *inside* another component:

```js
const App = () => {
  const Places = ({ places }) => <View>...</View>; // NEW function object on EVERY App render!
  return <Places ... />;
};
```

React sees a *different component type* every render → it unmounts the old tree and remounts a fresh one → any state inside `Places` is lost, images flicker, inputs lose focus, animations restart. **Components must be defined at module level, not inside render functions.** This codebase follows the rule — `Places` outside `App`, `Metric` outside `Current`.

### 11.8 Conditional rendering edge cases

```jsx
{placeWeather.current && <Current weather={placeWeather.current} />}
```

- If `current` is `null` → renders `null` (nothing). Good.
- If `current` were `0` or `""` → renders `0`/`""` on screen. Not applicable here (SDK returns object or null).
- For boolean toggles (`showSearch`), `&&` is perfect.
- For "A or B" (saved vs home), use ternary `cond ? <A/> : <B/>` — clearer than `cond && <A/>` + `!cond && <B/>`.

### 11.9 Style arrays and conditional styles

```jsx
<Text style={[styles.tabLabel, { color: tab === 'home' ? '#111827' : '#9CA3AF' }]}>Today</Text>
<View style={[styles.metric, last && { borderRightWidth: 0 }]}>
```

RN flattens style arrays left-to-right; later entries override earlier ones. `last && {...}` is either an object (applied) or `false`/`undefined` (ignored). This is the *inline override* pattern: reusable base style + contextual tweak without defining a second `StyleSheet` entry.

### 11.10 `key` uniqueness per list, not globally

Keys only need to be unique *within the list they're in* (search results vs saved list vs hourly cards — keys can coincide across lists). Within a list, `key` must be stable and unique:

- Search: `key={place.id}` — API ID, unique.
- Saved: `key={\`${lat}-${lng}\`}` — coordinate pair, unique (same as `samePlace`).
- Hourly/Daily: `key={time}` / `key={date}` — timestamp, unique.

### 11.11 Optional chaining & nullish coalescing

```js
address?.city || address?.district || address?.region || 'Current location'
selectedPlace?.name ?? 'Loading'
```

- `?.` — if left side is `null`/`undefined`, yield `undefined` instead of throwing `TypeError`. `address?.city` is `undefined` if `address` is null.
- `||` — fallback on *falsy* (`undefined`, `null`, `""`, `0`, `false`). Good for "try this string, else that."
- `??` — fallback on *nullish* (`null`/`undefined` only, not `""`/`0`/`false`). More precise when `""` is a valid value. `selectedPlace?.name ?? 'Loading'` means: use `name` unless `selectedPlace` is null. If `name` were `""`, `??` would keep `""` (correct — user might clear a name), whereas `||` would replace it with `'Loading'`.

---

## 12. Bugs, dead code, and tech debt already in the repo

Found while reading the code. None break the app, but they're good code-review catches.

| Location | Issue | Severity / Fix |
|---|---|---|
| `App.js` lines 171 & 186 | Duplicate `<StatusBar style="auto" />` — one at root, one inside `ScrollView`. The second does nothing. | Low. Delete line 186. |
| `App.js` line 51 | `handleSelectedPlace = (place) => {...}` shadows state `place`. Works, but confusing. | Low. Rename arg to `selected` / `p`. Same in `getPlaces = async (place) => {}`. |
| `Daily.js` lines 57–60 | Dead code: computes a date string and discards it. Probably leftover from debugging. | Low. Delete. |
| `Daily.js` `styles.dayCard` defined twice (lines 106–112, 113–121) | Duplicate key in `StyleSheet.create`. JS object semantics: second definition wins (the `width: 115` one). First is silently discarded. No error thrown. | **Medium.** Delete the first `dayCard` block. This is exactly the kind of silent bug `npx expo lint` / review should catch. |
| `Daily.js` vs `Current.js` | `weatherDescriptions` map duplicated verbatim in both files. DRY violation. | Medium. Extract to `weatherDescriptions.js` and import in both. |
| `Hourly.js` `nowHour` logic | `Math.floor(Date.now()/1000/interval)*interval` assumes the API's hourly grid aligns to epoch hour boundaries. True for Open-Meteo, but fragile. | Low. Add a comment documenting the assumption. |
| `App.js` `useEffect` has `console.log(selectedPlace)` inside the location effect | Leftover debug log. Logs `null` on mount. | Low. Remove or gate behind `__DEV__`. |
| Weather fetch has no error state | If `fetchWeatherApi` rejects (network down), Promise rejection is unhandled → console error, weather stays stale/blank, no user feedback. | **Medium.** Add `try/catch` + error banner. See §13. |
| Geocoding fetch has no cancellation | Rapid double-Search could race (first resolves after second, overwrites correct results). | Low. Add `AbortController`. |
| `Hourly`/`Daily` horizontal `ScrollView` inside vertical `ScrollView` | Works (different axes), but on Android, nested vertical+horizontal scroll can feel janky if the parent scroll locks. | Low. Acceptable for now; don't add `nestedScrollEnabled` unless Android reports it. |
| `app.json` has no location permission strings | Dev builds (`eas build --profile development`) will fail permission request on Android/iOS without them. | **Medium.** Add `android.permissions` + `ios.infoPlist.NSLocationWhenInUseUsageDescription` before any EAS build. |
| `AGENTS.md` says "Use Expo Router" but app uses `useState` tabs | Documentation/code drift. No bug, but new contributors will be confused. | Low. Update `AGENTS.md` or migrate to Router (see §13). |

---

## 13. How to debug & extend this app

### 13.1 Debugging basics

- **Red screen error:** RN shows a full-screen error with the stack trace. Read the *first line* (e.g. "Text strings must be rendered within a <Text> component") — that's usually the cause.
- **`console.log` works everywhere** — in components, effects, handlers. In Expo Go it appears in the terminal where `npx expo start` runs. `console.log(place)` in `App` will print on every re-render (which is why the leftover log in §12 is noisy).
- **React DevTools:** The [React DevTools](https://react.dev/learn/react-developer-tools) browser extension also works for Expo (via `--dev-client` or Metro). Not required for this app.
- **Stale state bugs:** Log the state variable *after* the setter is called but *before* the next render — `setPlace(x); console.log(place)` will show the *old* value (state updates asynchronously). Log inside the effect that depends on the state to see the new value.

### 13.2 How to add a feature (worked example: Fahrenheit/Celsius toggle)

1. **Add state in `App`:** `const [unit, setUnit] = useState('C');`
2. **Pass down:** `<Current weather={placeWeather.current} unit={unit} />` (and Hourly/Daily).
3. **Add a toggle UI:** A `Pressable` in the header that does `onPress={() => setUnit(u => u === 'C' ? 'F' : 'C')}` (functional update, §11.3).
4. **Convert in display components:** In `Current.js`, `Math.round(unit === 'F' ? temp * 9/5 + 32 : temp)`.
5. **No changes to `App`'s effects** — the fetch still returns Celsius; conversion is purely presentational. This is the payoff of the "App owns state, components are dumb" architecture.

### 13.3 How to refactor `App.js` (when it grows past ~300 lines)

Extract hooks (custom hooks are just functions that call `useState`/`useEffect`):

```
hooks/useLocation.js  → getUserLocation effect + selectedPlace-from-GPS
hooks/useSearch.js    → place, places, setPlace, search effect
hooks/useWeather.js   → placeWeather, fetch effect
hooks/useSavedPlaces.js → savedPlaces, toggleSaved, removeSaved
```

`App` then becomes: `const { places, search } = useSearch(); const { weather } = useWeather(selectedPlace);` — same data flow, smaller component, each hook independently testable.

### 13.4 Recommended improvements (priority order)

1. **Error + loading states** for weather fetch (spinner / error banner / retry). Currently silent failures.
2. **Location permission strings in `app.json`** before any EAS build.
3. **Deduplicate `weatherDescriptions`** into a shared module.
4. **Fix duplicate `dayCard` and dead code in `Daily.js`** and duplicate `StatusBar` in `App.js`.
5. **Add `AbortController`** to the Geocoding effect for cancellation.
6. **Pull-to-refresh** on the `ScrollView` (`refreshing` + `onRefresh`) — easy win with `RefreshControl`.
7. **Persist last selected place** (AsyncStorage) so cold start shows yesterday's city instead of always GPS.
8. **Migrate to Expo Router** (per `AGENTS.md`) when you need deep links or more screens — only if needed; the current `tab` state is fine for two screens.

---

## 14. Glossary

| Term | Meaning |
|---|---|
| **Component** | A function returning JSX. Capitalized name = component, lowercase = native tag. |
| **JSX** | XML-like syntax that compiles to JS objects describing UI. `{...}` embeds JS. |
| **Props** | Data passed parent→child via attributes. Read-only in the child. |
| **State (`useState`)** | Data the component *owns* and can update via its setter. Triggers re-render. |
| **Derived state** | Value computed from other state in render (`isSaved`), not stored via `useState`. Prefer this. |
| **Hook** | Function starting with `use` (`useState`, `useEffect`) that plugs into React's lifecycle. Must be called unconditionally at top level. |
| **`useEffect`** | Runs a side-effect (fetch, storage, location) after render. Deps array controls when it re-runs. |
| **`key`** | Stable unique ID for list items, used by React's reconciler to track items across renders. |
| **Controlled component** | Input whose `value` is driven by state + `onChange`. React owns the value. |
| **Closure** | A function remembering variables from its enclosing scope (e.g. `() => onSelect(place)` remembers that row's `place`). |
| **Functional update** | `setState(prev => next)` — receives latest state, safer under batching. |
| **AsyncStorage** | React Native key-value persistent store (strings only, JSON-encode objects). |
| **Expo Go** | Phone app that runs this JS bundle in a native shell without a custom build. |
| **Metro** | JS bundler / dev server for React Native (the `npx expo start` process). |
| **WMO code** | Standard weather condition integer (0, 1, 45, 61, ...) used by Open-Meteo. Mapped to icons in `WeatherIcon.js`. |
| **Open-Meteo** | Free, open weather API (no key). This app uses Geocoding + Forecast endpoints. |
| **Ionicons** | Icon font glyph set from `@expo/vector-icons`. Named icons (`sunny`, `cloud`, `rainy`, ...). |
| **StyleSheet** | `StyleSheet.create({...})` — documents RN styles, avoids recreating style objects per render. |

---

### Checklist for new contributors

- [ ] Run the app (`npx expo start`), grant location, see current weather.
- [ ] Search a city, tap a result, see forecast change.
- [ ] Bookmark it, switch to Saved tab, tap it back.
- [ ] Read §2 (mental model) and §11.1 (`onPress` shapes) — those two explain most of the codebase.
- [ ] Before editing `App.js` `params` arrays, re-read §5.8 (positional API coupling) and the matching destructures in `Current`/`Hourly`/`Daily`.

*Happy hacking. Ping the team in the project chat if the red screen appears — that's our rite of passage.*

