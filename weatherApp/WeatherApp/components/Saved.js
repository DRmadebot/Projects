import React from 'react';
import { View, Text, Pressable, ScrollView, StyleSheet } from 'react-native';
import { Ionicons } from '@expo/vector-icons';

const Saved = ({ places, onSelect, onRemove }) => (
  <ScrollView contentContainerStyle={styles.list}>
    <Text style={styles.title}>Saved places</Text>

    {places.length === 0 ? (
      <View style={styles.empty}>
        <View style={styles.emptyIcon}>
          <Ionicons name="location-outline" size={34} color="#9CA3AF" />
        </View>
        <Text style={styles.emptyTitle}>No saved places</Text>
        <Text style={styles.emptyText}>Tap the bookmark on a city to save it.</Text>
      </View>
    ) : (
      places.map((place) => (
        <View key={`${place.latitude}-${place.longitude}`} style={styles.row}>
          <Pressable style={styles.info} onPress={() => onSelect(place)}>
            <Text style={styles.name}>{place.name}</Text>
            <Text style={styles.region}>{place.admin1 || place.country}</Text>
          </Pressable>
          <Pressable style={styles.remove} onPress={() => onRemove(place)}>
            <Ionicons name="close" size={21} color="#9CA3AF" />
          </Pressable>
        </View>
      ))
    )}
  </ScrollView>
);

const styles = StyleSheet.create({
  list: { padding: 20 },
  title: { fontSize: 27, fontWeight: '600', color: '#111827', marginBottom: 20 },
  row: {
    flexDirection: 'row',
    alignItems: 'center',
    marginBottom: 12,
    paddingHorizontal: 20,
    paddingVertical: 16,
    borderRadius: 22,
    backgroundColor: '#F9FAFB',
  },
  info: { flex: 1 },
  name: { fontSize: 18, fontWeight: '600', color: '#111827' },
  region: { marginTop: 4, fontSize: 14, color: '#9CA3AF' },
  remove: { width: 40, height: 40, alignItems: 'center', justifyContent: 'center' },
  empty: { marginTop: 128, alignItems: 'center', paddingHorizontal: 32 },
  emptyIcon: {
    width: 80,
    height: 80,
    borderRadius: 40,
    backgroundColor: '#F3F4F6',
    alignItems: 'center',
    justifyContent: 'center',
  },
  emptyTitle: { marginTop: 20, fontSize: 18, fontWeight: '600', color: '#111827' },
  emptyText: { marginTop: 8, textAlign: 'center', lineHeight: 24, color: '#9CA3AF' },
});

export default Saved;