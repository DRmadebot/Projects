# Atmos Code Explanation

Use this folder as a presentation guide for explaining the project.

## Reading order

1. [Project Overview](00-Project-Overview.md)
2. [Architecture and Data Flow](01-Architecture-and-Data-Flow.md)
3. [Weather Service](02-Weather-Service.md)
4. [Today Screen](03-Today-Screen.md)
5. [Forecast Screen](04-Forecast-Screen.md)
6. [Search Screen](05-Search-Screen.md)
7. [Saved Screen](06-Saved-Screen.md)
8. [Settings Screen](07-Settings-Screen.md)
9. [Navigation](08-Navigation.md)
10. [Weather Icon Component](09-WeatherIcon-Component.md)
11. [NativeWind and Styling](10-NativeWind-and-Styling.md)
12. [Expo and Build Configuration](11-Expo-and-Build-Configuration.md)
13. [AsyncStorage and Persistence](12-AsyncStorage-and-Persistence.md)
14. [GPS Location](13-GPS-Location.md)
15. [Running and Presenting](14-Running-and-Presenting.md)
16. [Entry and Support Files](15-Entry-And-Support-Files.md)

## Best 30-second project explanation

> Atmos is a React Native weather application built with Expo. It gets the user's location through expo-location, converts that location into coordinates, sends those coordinates to the Open-Meteo API, and displays current, hourly, and weekly weather. Expo Router handles navigation, NativeWind handles styling, and AsyncStorage saves the selected location and bookmarked places.
