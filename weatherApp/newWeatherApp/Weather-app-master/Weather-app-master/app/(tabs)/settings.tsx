import AsyncStorage from '@react-native-async-storage/async-storage';
import * as Location from 'expo-location';
import { Alert, Pressable, Switch, Text, View } from 'react-native';
import { SafeAreaView } from 'react-native-safe-area-context';
import { Ionicons } from '@expo/vector-icons';
import { useState } from 'react';
import { DEFAULT_PLACE, selectPlace, UNITS_KEY } from '../../lib/weather';

export default function SettingsScreen() {
  const [metric, setMetric] = useState(true);

  async function useCurrentLocation() {
    const { status } = await Location.requestForegroundPermissionsAsync();
    if (status !== 'granted') {
      Alert.alert('Location access', 'Enable location permission to use your current position.');
      return;
    }
    const location = await Location.getCurrentPositionAsync({});
    const reverse = await Location.reverseGeocodeAsync(location.coords);
    await selectPlace({
      name:
        reverse[0]?.city ??
        reverse[0]?.district ??
        reverse[0]?.subregion ??
        reverse[0]?.region ??
        reverse[0]?.street ??
        reverse[0]?.formattedAddress?.split(',')[0] ??
        'Current location',
      latitude: location.coords.latitude,
      longitude: location.coords.longitude,
      country: reverse[0]?.country ?? undefined,
      admin1: reverse[0]?.region ?? undefined,
    });
    Alert.alert('Location updated', 'Atmos will show weather for your current location.');
  }

  async function toggleUnits(value: boolean) {
    setMetric(value);
    await AsyncStorage.setItem(UNITS_KEY, value ? 'metric' : 'imperial');
  }

  return (
    <SafeAreaView className="flex-1 bg-white">
      <View className="px-5 pt-2">
        <Text className="text-[13px] font-semibold uppercase tracking-[2px] text-gray-400">Atmos</Text>
        <Text className="mt-1 text-[27px] font-semibold text-gray-900">Settings</Text>
      </View>
      <View className="mt-8 px-5">
        <Pressable onPress={useCurrentLocation} className="flex-row items-center rounded-[22px] bg-gray-50 px-5 py-5">
          <View className="h-11 w-11 items-center justify-center rounded-full bg-white">
            <Ionicons name="navigate" size={21} color="#111827" />
          </View>
          <View className="ml-4 flex-1">
            <Text className="text-base font-semibold text-gray-900">Use current location</Text>
            <Text className="mt-1 text-sm text-gray-400">Automatically update weather</Text>
          </View>
          <Ionicons name="chevron-forward" size={20} color="#D1D5DB" />
        </Pressable>
        <View className="mt-3 flex-row items-center rounded-[22px] bg-gray-50 px-5 py-4">
          <View className="h-11 w-11 items-center justify-center rounded-full bg-white">
            <Ionicons name="speedometer-outline" size={21} color="#111827" />
          </View>
          <View className="ml-4 flex-1">
            <Text className="text-base font-semibold text-gray-900">Metric units</Text>
            <Text className="mt-1 text-sm text-gray-400">{metric ? 'Celsius, km/h' : 'Fahrenheit, mph'}</Text>
          </View>
          <Switch value={metric} onValueChange={toggleUnits} trackColor={{ false: '#D1D5DB', true: '#111827' }} />
        </View>
        <Pressable onPress={async () => { await selectPlace(DEFAULT_PLACE); Alert.alert('Default restored', 'San Francisco is selected.'); }} className="mt-8 items-center py-3">
          <Text className="text-sm font-medium text-gray-400">Restore default location</Text>
        </Pressable>
      </View>
    </SafeAreaView>
  );
}
