import React from 'react';
import WeatherIcon from './WeatherIcon';
import { View, Text, StyleSheet, ScrollView } from 'react-native';

const Hourly = ({ weather }) => {
    if (!weather) return null;

    const values = Array.from(
        { length: 2 },
        (_, i) => weather.variables(i).valuesArray()
    );

    const temperature = values[0];
    const weatherCode = values[1];

    const startTime = Number(weather.time());
    const interval = Number(weather.interval());
    const nowHour = Math.floor(Date.now() / 1000 / interval) * interval;

    const times = Array.from(
    { length: temperature.length },
    (_, i) => startTime + i * interval
    );

    

    return (
        <View style={styles.container}>
        <Text style={styles.heading}>Today</Text>
            <ScrollView horizontal showsHorizontalScrollIndicator={false}>
                {times.slice(0, 24).map((time, i) => (
                    <View key={time} style={styles.hourCard}>
                        <Text style={styles.time}>
                            {time === nowHour
                                ? 'Now'
                                : new Date(time * 1000).toLocaleTimeString('en-US', {
                                    hour: 'numeric',
                                    hour12: true
                                })}
                        </Text>
                        <View style={styles.icon}>
                            <WeatherIcon code={weatherCode[i]} size={28} />
                        </View>
                        <Text style={styles.temperature}>{Math.round(temperature[i])}°</Text>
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

    heading: { fontSize: 18, fontWeight: '600', color: '#111827', marginBottom: 16 },

    hourCard: {
    width: 72,
    marginRight: 12,
    paddingVertical: 16,
    borderRadius: 20,
    backgroundColor: '#F9FAFB',
    alignItems: 'center',
    },
    time: { fontSize: 12, fontWeight: '500', color: '#9CA3AF' },
    icon: { marginVertical: 12 },
    temperature: { fontSize: 18, fontWeight: '600', color: '#111827' },
});

export default Hourly;