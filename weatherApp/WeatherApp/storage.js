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