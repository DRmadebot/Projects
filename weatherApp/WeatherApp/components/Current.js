
import React from 'react';
import { Ionicons } from '@expo/vector-icons';
import WeatherIcon from './WeatherIcon';
import { View, Text, StyleSheet } from 'react-native';

const weatherDescriptions = {
  0: "Clear sky",
  1: "Mainly clear",
  2: "Partly cloudy",
  3: "Overcast",
  45: "Fog",
  48: "Depositing rime fog",
  51: "Light drizzle",
  53: "Moderate drizzle",
  55: "Dense drizzle",
  56: "Freezing drizzle",
  57: "Dense freezing drizzle",
  61: "Slight rain",
  63: "Moderate rain",
  65: "Heavy rain",
  66: "Freezing rain",
  67: "Heavy freezing rain",
  71: "Slight snowfall",
  73: "Moderate snowfall",
  75: "Heavy snowfall",
  77: "Snow grains",
  80: "Slight rain showers",
  81: "Moderate rain showers",
  82: "Violent rain showers",
  85: "Slight snow showers",
  86: "Heavy snow showers",
  95: "Thunderstorm",
  96: "Thunderstorm with slight hail",
  99: "Thunderstorm with heavy hail"
};

const Current = ({ weather }) => {
  if (!weather) return null;

  const values = Array.from(
    { length: 6 },
    (_, i) => weather.variables(i).value()
  );

  const [
    temperature,
    humidity,
    apparentTemperature,
    precipitation,
    weatherCode,
    windSpeed
  ] = values;

  const weatherDescription =
    weatherDescriptions[weatherCode] || "Unknown";
    return (
    <View style={styles.container}>
      <View style={styles.main}>
        <WeatherIcon code={weatherCode} size={90} />
        <Text style={styles.temperature}>{Math.round(temperature)}°C</Text>
        <Text style={styles.description}>{weatherDescription}</Text>
        <Text style={styles.feelsLike}>
          Feels like {Math.round(apparentTemperature)}°
        </Text>
      </View>

      <View style={styles.metrics}>
        <Metric icon="water-outline" value={`${Math.round(humidity)}%`} label="Humidity" />
        <Metric icon="speedometer-outline" value={`${Math.round(windSpeed)} km/h`} label="Wind" />
        <Metric icon="rainy-outline" value={`${precipitation.toFixed(1)} mm`} label="Rain" last />
      </View>
    </View>
  );
};

const Metric = ({ icon, value, label, last }) => (
  <View style={[styles.metric, last && { borderRightWidth: 0 }]}>
    <Ionicons name={icon} size={20} color="#9CA3AF" />
    <Text style={styles.metricValue}>{value}</Text>
    <Text style={styles.metricLabel}>{label}</Text>
  </View>
);

const styles = StyleSheet.create({
  container: { padding: 16 },
  main: { alignItems: 'center', marginTop: 24 },
  temperature: {
    marginTop: 20,
    fontSize: 92,
    lineHeight: 100,
    fontWeight: '300',
    letterSpacing: -5,
    color: '#030712',
  },
  description: { fontSize: 20, fontWeight: '500', color: '#374151' },
  feelsLike: { marginTop: 8, fontSize: 14, color: '#9CA3AF' },
  metrics: {
    flexDirection: 'row',
    marginTop: 40,
    paddingVertical: 20,
    paddingHorizontal: 8,
    borderRadius: 24,
    backgroundColor: '#F9FAFB',
  },
  metric: {
    flex: 1,
    alignItems: 'center',
    borderRightWidth: 1,
    borderColor: '#E5E7EB',
  },
  metricValue: { marginTop: 8, fontSize: 14, fontWeight: '600', color: '#111827' },
  metricLabel: { marginTop: 4, fontSize: 11, color: '#9CA3AF' },
});

export default Current;