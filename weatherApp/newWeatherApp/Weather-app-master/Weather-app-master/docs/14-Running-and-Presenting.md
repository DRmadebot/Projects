# Running and Demonstrating the Project

## Install dependencies

```powershell
cd E:\Manomoy\PEC\Hackathons\Weather-app
npm install
```

## Run on Android

```powershell
npx expo start --android
```

Start an emulator, or run Expo Go on an Android phone.

## Run in a browser

```powershell
npx expo start --web --clear
```

Then open the URL shown by Expo, usually `http://localhost:8081`.

## Useful teacher demonstration order

1. Start with the Today screen and explain GPS loading.
2. Explain the Open-Meteo API request.
3. Search for a city and select it.
4. Open the Forecast tab.
5. Save a city and open it from the Saved tab.
6. Use Settings to select the current GPS location.
7. Explain that locations persist because AsyncStorage stores them.

## Suggested viva questions

### Why is Expo used?

It provides a React Native development environment, native modules, bundling, and tools for Android, iOS, and web.

### Why is Open-Meteo used?

It provides weather and geocoding APIs without requiring an API key for basic requests.

### What is TypeScript's role?

It provides compile-time type checking and describes the expected API and component data.

### Why is NativeWind used?

It allows rapid, consistent styling using utility classes while producing React Native styles.

### Why is AsyncStorage used?

It saves selected and bookmarked locations locally between app launches.
