import { useCallback, useState } from 'react';
import AsyncStorage from '@react-native-async-storage/async-storage';
import { Pressable, ScrollView, Text, View } from 'react-native';
import { SafeAreaView } from 'react-native-safe-area-context';
import { Ionicons } from '@expo/vector-icons';
import { Link, router, useFocusEffect } from 'expo-router';
import { Place, removePlace, SAVED_PLACES_KEY, selectPlace } from '../../lib/weather';

export default function SavedScreen() {
  const [places, setPlaces] = useState<Place[]>([]);

  const load = useCallback(async () => {
    const raw = await AsyncStorage.getItem(SAVED_PLACES_KEY);
    setPlaces(raw ? JSON.parse(raw) : []);
  }, []);

  useFocusEffect(useCallback(() => { load(); }, [load]));

  async function choose(place: Place) {
    await selectPlace(place);
    router.replace('/(tabs)');
  }

  return (
    <SafeAreaView className="flex-1 bg-white">
      <View className="px-5 pt-2">
        <Text className="text-[13px] font-semibold uppercase tracking-[2px] text-gray-400">Atmos</Text>
        <Text className="mt-1 text-[27px] font-semibold text-gray-900">Saved places</Text>
      </View>
      <ScrollView contentContainerStyle={{ padding: 20 }}>
        {places.length === 0 ? (
          <View className="mt-32 items-center px-8">
            <View className="h-20 w-20 items-center justify-center rounded-full bg-gray-100">
              <Ionicons name="location-outline" size={34} color="#9CA3AF" />
            </View>
            <Text className="mt-5 text-lg font-semibold text-gray-900">No saved places</Text>
            <Text className="mt-2 text-center leading-6 text-gray-400">Search for a city and save it for quick access.</Text>
            <Link href="/search" asChild>
              <Pressable className="mt-6 rounded-full bg-gray-900 px-6 py-3">
                <Text className="font-semibold text-white">Find a place</Text>
              </Pressable>
            </Link>
          </View>
        ) : places.map((place) => (
          <View key={`${place.latitude}-${place.longitude}`} className="mb-3 flex-row items-center rounded-[22px] bg-gray-50 px-5 py-4">
            <Pressable className="flex-1" onPress={() => choose(place)}>
              <Text className="text-lg font-semibold text-gray-900">{place.name}</Text>
              <Text className="mt-1 text-sm text-gray-400">{place.admin1 ?? place.country}</Text>
            </Pressable>
            <Pressable
              className="h-10 w-10 items-center justify-center"
              onPress={async () => { await removePlace(place); load(); }}
            >
              <Ionicons name="close" size={21} color="#9CA3AF" />
            </Pressable>
          </View>
        ))}
      </ScrollView>
    </SafeAreaView>
  );
}
