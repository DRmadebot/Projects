import { useCallback, useState } from 'react';
import { ActivityIndicator, ScrollView, Text, View } from 'react-native';
import { SafeAreaView } from 'react-native-safe-area-context';
import { useFocusEffect } from 'expo-router';
import { fetchWeather, getSelectedPlace, weatherMeta, WeatherData } from '../../lib/weather';
import WeatherIcon from '../../components/WeatherIcon';

export default function ForecastScreen() {
  const [weather, setWeather] = useState<WeatherData>();
  const [loading, setLoading] = useState(true);

  const load = useCallback(async () => {
    try {
      const place = await getSelectedPlace();
      setWeather(await fetchWeather(place));
    } finally {
      setLoading(false);
    }
  }, []);

  useFocusEffect(useCallback(() => { setLoading(true); load(); }, [load]));

  return (
    <SafeAreaView className="flex-1 bg-white">
      <View className="px-5 pt-2">
        <Text className="text-[13px] font-semibold uppercase tracking-[2px] text-gray-400">Atmos</Text>
        <Text className="mt-1 text-[27px] font-semibold text-gray-900">7-day forecast</Text>
      </View>
      {loading && !weather ? (
        <View className="flex-1 items-center justify-center"><ActivityIndicator color="#111827" /></View>
      ) : weather && (
        <ScrollView contentContainerStyle={{ paddingHorizontal: 20, paddingTop: 30, paddingBottom: 30 }}>
          {weather.daily.time.map((date, index) => {
            const day = index === 0
              ? 'Today'
              : new Date(`${date}T12:00:00`).toLocaleDateString([], { weekday: 'short' });
            return (
              <View key={date} className="mb-3 flex-row items-center rounded-[22px] bg-gray-50 px-5 py-4">
                <View className="w-[76px]">
                  <Text className="text-base font-semibold text-gray-900">{day}</Text>
                  <Text className="mt-1 text-xs text-gray-400">
                    {new Date(`${date}T12:00:00`).toLocaleDateString([], { month: 'short', day: 'numeric' })}
                  </Text>
                </View>
                <View className="w-[66px] items-center">
                  <WeatherIcon code={weather.daily.weather_code[index]} size={34} />
                </View>
                <Text className="ml-1 flex-1 text-sm text-gray-500" numberOfLines={1}>
                  {weatherMeta(weather.daily.weather_code[index]).label}
                </Text>
                <Text className="ml-2 text-lg font-semibold text-gray-900">
                  {Math.round(weather.daily.temperature_2m_max[index])}°
                </Text>
                <Text className="ml-3 text-lg text-gray-400">
                  {Math.round(weather.daily.temperature_2m_min[index])}°
                </Text>
              </View>
            );
          })}
        </ScrollView>
      )}
    </SafeAreaView>
  );
}
