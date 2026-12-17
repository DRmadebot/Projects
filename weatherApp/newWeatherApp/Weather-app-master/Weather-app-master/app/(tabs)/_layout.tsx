import { Tabs } from 'expo-router';
import { Ionicons } from '@expo/vector-icons';

export default function TabLayout() {
  return (
    <Tabs
      screenOptions={{
        headerShown: false,
        tabBarActiveTintColor: '#111827',
        tabBarInactiveTintColor: '#9CA3AF',
        tabBarStyle: {
          height: 72,
          paddingTop: 8,
          paddingBottom: 10,
          borderTopColor: '#F3F4F6',
          backgroundColor: '#FFFFFF',
        },
      }}
    >
      <Tabs.Screen
        name="index"
        options={{
          title: 'Today',
          tabBarIcon: ({ color, size }) => <Ionicons name="cloud-outline" color={typeof color === 'string' ? color : '#9CA3AF'} size={typeof size === 'number' ? size : 24} />,
        }}
      />
      <Tabs.Screen
        name="forecast"
        options={{
          title: 'Forecast',
          tabBarIcon: ({ color, size }) => <Ionicons name="calendar-outline" color={typeof color === 'string' ? color : '#9CA3AF'} size={typeof size === 'number' ? size : 24} />,
        }}
      />
      <Tabs.Screen
        name="saved"
        options={{
          title: 'Saved',
          tabBarIcon: ({ color, size }) => <Ionicons name="location-outline" color={typeof color === 'string' ? color : '#9CA3AF'} size={typeof size === 'number' ? size : 24} />,
        }}
      />
      <Tabs.Screen
        name="settings"
        options={{
          title: 'Settings',
          tabBarIcon: ({ color, size }) => <Ionicons name="options-outline" color={typeof color === 'string' ? color : '#9CA3AF'} size={typeof size === 'number' ? size : 24} />,
        }}
      />
    </Tabs>
  );
}
