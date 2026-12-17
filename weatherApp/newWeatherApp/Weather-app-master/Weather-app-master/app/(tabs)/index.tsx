import { useCallback, useEffect, useRef, useState } from 'react';
import { ActivityIndicator, Animated, Pressable, RefreshControl, ScrollView, Text, View } from 'react-native';
import { SafeAreaView } from 'react-native-safe-area-context';
import { Link, useFocusEffect } from 'expo-router';
import { Ionicons } from '@expo/vector-icons';
import AsyncStorage from '@react-native-async-storage/async-storage';
import * as Location from 'expo-location';
import { fetchWeather, getSelectedPlace, Place, SELECTED_PLACE_KEY, selectPlace, weatherMeta, WeatherData } from '../../lib/weather';
import WeatherIcon from '../../components/WeatherIcon';

export default function HomeScreen() {
  const [place, setPlace] = useState<Place>();
  const [weather, setWeather] = useState<WeatherData>();
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState('');
  const fade = useRef(new Animated.Value(0)).current;
  const rise = useRef(new Animated.Value(18)).current;

  const load = useCallback(async () => {
    setLoading(true);
    setError('');
    try {
      let selected = await getSelectedPlace();
      const savedSelection = await AsyncStorage.getItem(SELECTED_PLACE_KEY);

      if (!savedSelection) {
        try {
          const permission = await Location.requestForegroundPermissionsAsync();
          if (permission.status === 'granted') {
            const location = await Location.getCurrentPositionAsync({ accuracy: Location.Accuracy.Balanced });
            let name = 'Current location';
            try {
              const [address] = await Location.reverseGeocodeAsync(location.coords);
              name =
                address?.city ??
                address?.district ??
                address?.subregion ??
                address?.region ??
                address?.street ??
                address?.formattedAddress?.split(',')[0] ??
                name;
            } catch {}
            selected = {
              name,
              latitude: location.coords.latitude,
              longitude: location.coords.longitude,
              country: undefined,
              admin1: undefined,
            };
            await selectPlace(selected);
          }
        } catch {}
      }
      setPlace(selected);
      setWeather(await fetchWeather(selected));
    } catch {
      setError('Unable to load the weather. Check your connection.');
    } finally {
      setLoading(false);
    }
  }, []);

  useFocusEffect(useCallback(() => { load(); }, [load]));

  useEffect(() => {
    if (!weather) return;
    fade.setValue(0);
    rise.setValue(18);
    Animated.parallel([
      Animated.timing(fade, { toValue: 1, duration: 650, useNativeDriver: true }),
      Animated.spring(rise, { toValue: 0, damping: 18, stiffness: 140, mass: 0.8, useNativeDriver: true }),
    ]).start();
  }, [weather, fade, rise]);

  const dayPrefix = weather?.hourly.time[0]?.slice(0, 10);
  const hourly = weather?.hourly.time
    .map((time, index) => ({
      time,
      temperature: weather.hourly.temperature_2m[index],
      code: weather.hourly.weather_code[index],
    }))
    .filter((hour) => hour.time.slice(0, 10) === dayPrefix) ?? [];

  return (
    <SafeAreaView className="flex-1 bg-white" edges={['top']}>
      <ScrollView
        contentContainerStyle={{ paddingBottom: 32 }}
        refreshControl={<RefreshControl refreshing={loading && !!weather} onRefresh={load} tintColor="#111827" />}
      >
        <View className="px-5 pt-2">
          <View className="flex-row items-center justify-between">
            <View>
              <Text className="text-[13px] font-semibold uppercase tracking-[2px] text-gray-400">Atmos</Text>
              <Link href="/search" asChild>
                <Pressable className="mt-1 flex-row items-center">
                  <Text className="text-[27px] font-semibold text-gray-900">{place?.name ?? 'Loading'}</Text>
                  <Ionicons name="chevron-down" size={18} color="#111827" style={{ marginLeft: 6 }} />
                </Pressable>
              </Link>
            </View>
            <Link href="/search" asChild>
              <Pressable className="h-11 w-11 items-center justify-center rounded-full bg-gray-100">
                <Ionicons name="search" size={21} color="#111827" />
              </Pressable>
            </Link>
          </View>

          {loading && !weather ? (
            <View className="h-[440px] items-center justify-center"><ActivityIndicator color="#111827" /></View>
          ) : error ? (
            <View className="mt-20 items-center px-8">
              <Ionicons name="cloud-offline-outline" size={52} color="#9CA3AF" />
              <Text className="mt-5 text-center text-base text-gray-500">{error}</Text>
              <Pressable onPress={load} className="mt-6 rounded-full bg-gray-900 px-6 py-3">
                <Text className="font-semibold text-white">Try again</Text>
              </Pressable>
            </View>
          ) : weather && (
            <Animated.View style={{ opacity: fade, transform: [{ translateY: rise }] }}>
              <View className="mt-10 items-center">
                <WeatherIcon code={weather.current.weather_code} size={90} />
                <Text className="mt-5 text-[92px] font-light leading-[100px] tracking-[-5px] text-gray-950">
                  {Math.round(weather.current.temperature_2m)}°
                </Text>
                <Text className="text-xl font-medium text-gray-700">{weatherMeta(weather.current.weather_code).label}</Text>
                <Text className="mt-2 text-sm text-gray-400">
                  Feels like {Math.round(weather.current.apparent_temperature)}°
                </Text>
              </View>

              <View className="mt-10 flex-row rounded-[24px] bg-gray-50 px-2 py-5">
                <Metric icon="water-outline" value={`${weather.current.relative_humidity_2m}%`} label="Humidity" />
                <Metric icon="speedometer-outline" value={`${Math.round(weather.current.wind_speed_10m)} km/h`} label="Wind" />
                <Metric icon="rainy-outline" value={`${weather.current.precipitation} mm`} label="Rain" />
              </View>

              <View className="mt-8">
                <Text className="text-lg font-semibold text-gray-900">Today</Text>
                <ScrollView horizontal showsHorizontalScrollIndicator={false} nestedScrollEnabled className="mt-4">
                  {hourly.map((hour, index) => (
                    <View key={hour.time} className="mr-3 w-[72px] items-center rounded-[20px] bg-gray-50 py-4">
                      <Text className="text-xs font-medium text-gray-400">
                        {formatHour(hour.time, index, weather.hourly.time[0])}
                      </Text>
                      <View className="my-3"><WeatherIcon code={hour.code} size={28} /></View>
                      <Text className="text-lg font-semibold text-gray-900">{Math.round(hour.temperature)}°</Text>
                    </View>
                  ))}
                </ScrollView>
              </View>
            </Animated.View>
          )}
        </View>
      </ScrollView>
    </SafeAreaView>
  );
}

function formatHour(time: string, index: number, firstHour: string) {
  const hourNumber = Number(time.slice(11, 13));
  const current = new Date();
  const firstHourNumber = Number(firstHour.slice(11, 13));
  const isCurrentHour = hourNumber === current.getHours() && time.slice(0, 10) === current.toISOString().slice(0, 10)
    && hourNumber >= firstHourNumber;
  if (isCurrentHour) return 'Now';
  const period = hourNumber >= 12 ? 'PM' : 'AM';
  const hour = hourNumber % 12 || 12;
  return `${hour} ${period}`;
}

function Metric({ icon, value, label }: { icon: any; value: string; label: string }) {
  return (
    <View className="flex-1 items-center border-r border-gray-200 last:border-r-0">
      <Ionicons name={icon} size={20} color="#9CA3AF" />
      <Text className="mt-2 text-sm font-semibold text-gray-900">{value}</Text>
      <Text className="mt-1 text-[11px] text-gray-400">{label}</Text>
    </View>
  );
}
