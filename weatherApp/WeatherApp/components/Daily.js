import React from 'react';
import WeatherIcon from './WeatherIcon';
import { View, Text, StyleSheet, ScrollView } from 'react-native';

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

const Daily = ({ weather }) => {
  if (!weather) return null;

  const values = Array.from(
    { length: 4 },
    (_, i) => weather.variables(i).valuesArray()
  );

  const [
    weatherCode,
    maxTemp,
    minTemp,
    precipitationProbability
  ] = values;

// getting time in seconds
const dates = Array.from(
  { length: 7 },
  (_, i) => Number(weather.time()) + i * Number(weather.interval())
);

//converting time into a readable day
new Date(dates[0] * 1000).toLocaleDateString('en-US', {
  weekday: 'short'
});

  return (
    <View style={styles.container}>
        <Text style={styles.heading}>7 Day Forecast</Text>
        <ScrollView horizontal showsHorizontalScrollIndicator={false}>
            {dates.map((date, i) => (
                <View key={date} style={styles.dayCard}>
                    <WeatherIcon code={weatherCode[i]} size={30} />
                <Text>
                    {new Date(date * 1000).toLocaleDateString('en-US', {
                    weekday: 'long'
                    })}
                </Text>

                <Text>
                    {weatherDescriptions[weatherCode[i]] || 'Unknown'}
                </Text>

                <Text>
                    {maxTemp[i].toFixed(1)} / {minTemp[i].toFixed(1)}°C
                </Text>

                <Text>
                    Rain chance: {precipitationProbability[i]}%
                </Text>
                </View>
            ))}
        </ScrollView>
    </View>
  );
};



const styles = StyleSheet.create({
    container: {
        padding: 16,
    },

    heading: {
    fontSize: 22,
    fontWeight: 'bold',
    marginBottom: 12,
    },

    dayCard: {
    padding: 14,
    marginBottom: 8,
    backgroundColor: '#f2f4f7',
    borderRadius: 12,
    gap: 6,
    },
    dayCard: {
    width: 115,
    padding: 12,
    marginRight: 10,
    backgroundColor: '#f2f4f7',
    borderRadius: 12,
    alignItems: 'center',
    gap: 10,
    },

    weatherIcon: {
    fontSize: 30,
    },
});



export default Daily;