import { useEffect, useState } from 'react';
import { ActivityIndicator, Pressable, ScrollView, Text, TextInput, View } from 'react-native';
import { SafeAreaView } from 'react-native-safe-area-context';
import { router } from 'expo-router';
import { Ionicons } from '@expo/vector-icons';
import { Place, savePlace, searchPlaces, selectPlace } from '../lib/weather';

export default function SearchScreen() {
  const [query, setQuery] = useState('');
  const [results, setResults] = useState<Place[]>([]);
  const [loading, setLoading] = useState(false);

  useEffect(() => {
    const timer = setTimeout(async () => {
      if (!query.trim()) {
        setResults([]);
        return;
      }
      setLoading(true);
      try {
        setResults(await searchPlaces(query));
      } catch {
        setResults([]);
      } finally {
        setLoading(false);
      }
    }, 350);
    return () => clearTimeout(timer);
  }, [query]);

  async function openPlace(place: Place) {
    await selectPlace(place);
    router.dismissTo('/(tabs)');
  }

  return (
    <SafeAreaView className="flex-1 bg-white">
      <View className="px-5">
        <View className="flex-row items-center justify-between">
          <Text className="text-2xl font-semibold text-gray-900">Choose a place</Text>
          <Pressable className="h-10 w-10 items-center justify-center" onPress={() => router.back()}>
            <Ionicons name="close" size={24} color="#111827" />
          </Pressable>
        </View>
        <View className="mt-6 flex-row items-center rounded-2xl bg-gray-100 px-4">
          <Ionicons name="search" size={20} color="#9CA3AF" />
          <TextInput
            autoFocus
            value={query}
            onChangeText={setQuery}
            placeholder="Search city or region"
            placeholderTextColor="#9CA3AF"
            className="h-14 flex-1 px-3 text-base text-gray-900"
          />
          {loading && <ActivityIndicator size="small" color="#111827" />}
        </View>
      </View>
      <ScrollView keyboardShouldPersistTaps="handled" contentContainerStyle={{ padding: 20, paddingTop: 24 }}>
        {!query && (
          <Text className="text-center text-sm leading-6 text-gray-400">Search for a city to see its current weather and forecast.</Text>
        )}
        {results.map((place) => (
          <View key={`${place.latitude}-${place.longitude}`} className="mb-3 flex-row items-center rounded-[20px] bg-gray-50 px-5 py-4">
            <Pressable className="flex-1" onPress={() => openPlace(place)}>
              <Text className="text-lg font-semibold text-gray-900">{place.name}</Text>
              <Text className="mt-1 text-sm text-gray-400">
                {[place.admin1, place.country].filter(Boolean).join(', ')}
              </Text>
            </Pressable>
            <Pressable
              className="h-11 w-11 items-center justify-center rounded-full bg-white"
              onPress={() => savePlace(place)}
            >
              <Ionicons name="bookmark-outline" size={20} color="#111827" />
            </Pressable>
          </View>
        ))}
      </ScrollView>
    </SafeAreaView>
  );
}
