import { StatusBar } from 'expo-status-bar';
import { StyleSheet, View,Text, TextInput,Button,ScrollView,Pressable } from 'react-native';
import React, { useState,useEffect } from 'react';
import { fetchWeatherApi } from "openmeteo";
import Current from './components/Current';
import * as Location from 'expo-location';
import Daily from './components/Daily';
import Hourly from './components/Hourly';
import { Ionicons } from '@expo/vector-icons';
import { getSavedPlaces, savePlace, removePlace } from './storage';
import Saved from './components/Saved';

const Places= ({places, onSelect}) =>{
  return(
    places.map(
    place => 
      <Pressable
        key={place.id}
        onPress={() => onSelect(place)}
        style={styles.placeItem}
      >
        <Text style={styles.placeName}>{place.name}</Text>
        <Text style={styles.placeLocation}>
          {place.admin1}, {place.country}
        </Text>
      </Pressable>
    )
  )
}

const App = () => {
  const [newPlace,setNewPlace]=useState("")
  const [showSearch, setShowSearch] = useState(false);
  const [place,setPlace]=useState("")
  const [places,setPlaces]=useState([])
  const [savedPlaces, setSavedPlaces] = useState([]);
  const [selectedPlace, setSelectedPlace] = useState(null);
  const [placeWeather,setPlaceWeather] = useState({
    current: null,
    hourly: null,
    daily: null
  });
  const [tab, setTab] = useState('home');

  const submitNewPlace = () =>{
    setPlace(newPlace)
    setNewPlace("")
    setShowSearch(false)
  }

  const handleSelectedPlace = (place) =>{
    setSelectedPlace(place)
    setShowSearch(false)
    setPlaces([])
    setPlace("")
  }

  useEffect(() => {
    getSavedPlaces().then(setSavedPlaces);
  }, []);

  useEffect(()=>{
    const getUserLocation = async () =>{
      try{
        const {status} = await Location.requestForegroundPermissionsAsync();
        if (status !== 'granted'){
          console.log("Permission denied");
          return;
        }

        const location = await Location.getCurrentPositionAsync({
          accuracy: Location.Accuracy.Balanced,
        });

        const { latitude, longitude } = location.coords;

        const [address] = await Location.reverseGeocodeAsync({
          latitude,
          longitude,
        });

        setSelectedPlace(current => current ?? {
          id: 'current-location',
          name: address?.city || address?.district ||
                address?.region || 'Current location',
          admin1: address?.region || '',
          country: address?.country || '',
          latitude,
          longitude,
        });
      }catch (error) {
        console.log('Could not get location:', error);
      }
    }

    if (selectedPlace === null) {
      getUserLocation();
      console.log(selectedPlace)
    }
  },[])

  useEffect(()=>{
    if (place === "") return;

    const getPlaces = async (place) =>{
    const data = await fetch(`https://geocoding-api.open-meteo.com/v1/search?name=${encodeURIComponent(place)}&count=5&language=en&format=json`)
    const places = await data.json()
    setPlaces(places.results || []);
    }

    getPlaces(place);
  },[place])

  useEffect(()=>{
    if (selectedPlace === null) return;

    const lat = selectedPlace.latitude
    const long = selectedPlace.longitude

    const url = "https://api.open-meteo.com/v1/forecast";
    const params = {
      latitude: lat,
      longitude: long,
      daily: ["weather_code", "temperature_2m_max", "temperature_2m_min", "precipitation_probability_max"],
      hourly: ["temperature_2m", "weather_code"],
      current: ["temperature_2m", "relative_humidity_2m", "apparent_temperature", "precipitation", "weather_code", "wind_speed_10m"],
      timezone: "auto",
    };

    const getPlaceData = async () =>{
      const responses = await fetchWeatherApi(url, params);
      const response = responses[0];

      const current = response.current();
      const hourly = response.hourly();
      const daily = response.daily();
      setPlaceWeather({
        current: current,
        hourly: hourly,
        daily: daily
      });
    }

    getPlaceData();

  },[selectedPlace])


  const isSaved = !!selectedPlace && savedPlaces.some(
    (p) => p.latitude === selectedPlace.latitude && p.longitude === selectedPlace.longitude
  );

  const toggleSaved = async () => {
    if (!selectedPlace) return;
    setSavedPlaces(
      isSaved ? await removePlace(selectedPlace) : await savePlace(selectedPlace)
    );
  };

  const openSaved = (place) => {
    setSelectedPlace(place);
    setTab('home');
  };

  const removeSaved = async (place) => {
    setSavedPlaces(await removePlace(place));
  };

  return (
    <View style={styles.root}>
      <StatusBar style="auto" />
      {tab === 'home' ? (
        <ScrollView style={styles.container}>
          <View style={styles.header}>
            <Text style={styles.placeTitle}>{selectedPlace?.name ?? 'Loading'}</Text>
            <View style={styles.headerButtons}>
              <Pressable style={styles.iconButton} onPress={toggleSaved}>
                <Ionicons name={isSaved ? 'bookmark' : 'bookmark-outline'} size={21} color="#111827" />
              </Pressable>
              <Pressable style={styles.iconButton} onPress={() => setShowSearch(s => !s)}>
                <Ionicons name="search" size={21} color="#111827" />
              </Pressable>
            </View>
          </View>

          <StatusBar style="auto" />
          {showSearch && (
            <View style={styles.searchContainer}>
              <TextInput
                style={styles.searchInput}
                value={newPlace}
                onChangeText={setNewPlace}
                placeholder="Search for a city..."
                placeholderTextColor="#888"
              />

              <Button title="Search" onPress={submitNewPlace} />
            </View>
          )}
          
          
          <Places places={places} onSelect={handleSelectedPlace}/>
          
          {placeWeather.current && (
            <Current weather={placeWeather.current} />
          )}
          
          {placeWeather.hourly && (
            <Hourly weather={placeWeather.hourly} />
          )}

          {placeWeather.daily && (
            <Daily weather={placeWeather.daily} />
          )}
          
        </ScrollView>
      ) : (
        <Saved places={savedPlaces} onSelect={openSaved} onRemove={removeSaved} />
      )}

      <View style={styles.tabBar}>
        <Pressable style={styles.tab} onPress={() => setTab('home')}>
          <Ionicons name="cloud-outline" size={24} color={tab === 'home' ? '#111827' : '#9CA3AF'} />
          <Text style={[styles.tabLabel, { color: tab === 'home' ? '#111827' : '#9CA3AF' }]}>Today</Text>
        </Pressable>
        <Pressable style={styles.tab} onPress={() => setTab('saved')}>
          <Ionicons name="location-outline" size={24} color={tab === 'saved' ? '#111827' : '#9CA3AF'} />
          <Text style={[styles.tabLabel, { color: tab === 'saved' ? '#111827' : '#9CA3AF' }]}>Saved</Text>
        </Pressable>
      </View>
        
      </View>
  );
}

const styles = StyleSheet.create({
  container: {
    flex: 1,
  },
  searchContainer: {
  flexDirection: 'row',
  alignItems: 'center',
  margin: 16,
  gap: 10,
  },

  searchInput: {
    flex: 1,
    height: 48,
    borderWidth: 1,
    borderColor: '#ccc',
    borderRadius: 12,
    paddingHorizontal: 14,
    fontSize: 16,
  },
  placeItem: {
  padding: 14,
  marginVertical: 5,
  marginHorizontal: 10,
  backgroundColor: '#eee',
  borderRadius: 10,
  },

  placeName: {
    fontSize: 16,
    fontWeight: 'bold',
  },

  placeLocation: {
    fontSize: 13,
    color: '#666',
    marginTop: 4,
  },
  header: {
  flexDirection: 'row',
  alignItems: 'center',
  justifyContent: 'space-between',
  marginHorizontal: 20,
  marginTop: 8,
  },
  placeTitle: { fontSize: 27, fontWeight: '600', color: '#111827' },
  iconButton: {
    width: 44,
    height: 44,
    borderRadius: 22,
    backgroundColor: '#F3F4F6',
    alignItems: 'center',
    justifyContent: 'center',
  },
  headerButtons: { flexDirection: 'row', gap: 10 },
  root: { flex: 1, backgroundColor: '#fff' },
  tabBar: {
    flexDirection: 'row',
    height: 72,
    paddingTop: 8,
    paddingBottom: 10,
    borderTopWidth: 1,
    borderTopColor: '#F3F4F6',
    backgroundColor: '#fff',
  },
  tab: { flex: 1, alignItems: 'center' },
  tabLabel: { marginTop: 2, fontSize: 11, fontWeight: '500' },
});

export default App