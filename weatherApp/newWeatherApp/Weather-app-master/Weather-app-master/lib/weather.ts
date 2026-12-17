import AsyncStorage from '@react-native-async-storage/async-storage';

export type Place = {
  name: string;
  latitude: number;
  longitude: number;
  country?: string;
  admin1?: string;
};

export type WeatherData = {
  current: {
    temperature_2m: number;
    apparent_temperature: number;
    relative_humidity_2m: number;
    precipitation: number;
    weather_code: number;
    wind_speed_10m: number;
    is_day: number;
  };
  hourly: {
    time: string[];
    temperature_2m: number[];
    weather_code: number[];
    precipitation_probability: number[];
  };
  daily: {
    time: string[];
    weather_code: number[];
    temperature_2m_max: number[];
    temperature_2m_min: number[];
    sunrise: string[];
    sunset: string[];
  };
};

export const DEFAULT_PLACE: Place = {
  name: 'San Francisco',
  latitude: 37.7749,
  longitude: -122.4194,
  admin1: 'California',
  country: 'United States',
};

export const SELECTED_PLACE_KEY = '@atmos:selected-place';
export const SAVED_PLACES_KEY = '@atmos:saved-places';
export const UNITS_KEY = '@atmos:units';

export async function searchPlaces(query: string): Promise<Place[]> {
  if (!query.trim()) return [];
  const response = await fetch(
    `https://geocoding-api.open-meteo.com/v1/search?name=${encodeURIComponent(query)}&count=12&language=en&format=json`,
  );
  if (!response.ok) throw new Error('Could not search locations');
  const data = await response.json();
  return (data.results ?? []).map((item: any) => ({
    name: item.name,
    latitude: item.latitude,
    longitude: item.longitude,
    country: item.country,
    admin1: item.admin1,
  }));
}

export async function fetchWeather(place: Place): Promise<WeatherData> {
  const params = new URLSearchParams({
    latitude: String(place.latitude),
    longitude: String(place.longitude),
    current: 'temperature_2m,relative_humidity_2m,apparent_temperature,is_day,precipitation,weather_code,wind_speed_10m',
    hourly: 'temperature_2m,weather_code,precipitation_probability',
    daily: 'weather_code,temperature_2m_max,temperature_2m_min,sunrise,sunset',
    timezone: 'auto',
    forecast_days: '7',
  });
  const response = await fetch(`https://api.open-meteo.com/v1/forecast?${params}`);
  if (!response.ok) throw new Error('Weather service is unavailable');
  return response.json();
}

export async function getSelectedPlace(): Promise<Place> {
  const value = await AsyncStorage.getItem(SELECTED_PLACE_KEY);
  return value ? JSON.parse(value) : DEFAULT_PLACE;
}

export async function selectPlace(place: Place) {
  await AsyncStorage.setItem(SELECTED_PLACE_KEY, JSON.stringify(place));
}

export async function savePlace(place: Place) {
  const raw = await AsyncStorage.getItem(SAVED_PLACES_KEY);
  const places: Place[] = raw ? JSON.parse(raw) : [];
  if (!places.some((item) => item.latitude === place.latitude && item.longitude === place.longitude)) {
    await AsyncStorage.setItem(SAVED_PLACES_KEY, JSON.stringify([...places, place]));
  }
}

export async function removePlace(place: Place) {
  const raw = await AsyncStorage.getItem(SAVED_PLACES_KEY);
  const places: Place[] = raw ? JSON.parse(raw) : [];
  await AsyncStorage.setItem(
    SAVED_PLACES_KEY,
    JSON.stringify(places.filter((item) => item.latitude !== place.latitude || item.longitude !== place.longitude)),
  );
}

export function weatherMeta(code: number) {
  if (code === 0) return { label: 'Clear sky', icon: 'sunny' as const, accent: '#F59E0B' };
  if (code <= 3) return { label: code === 1 ? 'Mostly sunny' : 'Partly cloudy', icon: 'partly-sunny' as const, accent: '#F59E0B' };
  if (code <= 48) return { label: 'Foggy', icon: 'cloud' as const, accent: '#64748B' };
  if (code <= 67) return { label: 'Light rain', icon: 'rainy' as const, accent: '#3B82F6' };
  if (code <= 77) return { label: 'Snow', icon: 'snow' as const, accent: '#60A5FA' };
  if (code <= 82) return { label: 'Rain showers', icon: 'rainy' as const, accent: '#3B82F6' };
  return { label: 'Thunderstorm', icon: 'thunderstorm' as const, accent: '#6366F1' };
}
