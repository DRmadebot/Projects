import { Ionicons } from '@expo/vector-icons';

const getMeta = (code) => {
  if (code === 0) return { icon: 'sunny', color: '#F59E0B' };
  if (code <= 3) return { icon: 'partly-sunny', color: '#F59E0B' };
  if (code <= 48) return { icon: 'cloud', color: '#64748B' };
  if (code <= 67) return { icon: 'rainy', color: '#3B82F6' };
  if (code <= 77) return { icon: 'snow', color: '#60A5FA' };
  if (code <= 82) return { icon: 'rainy', color: '#3B82F6' };
  if (code <= 86) return { icon: 'snow', color: '#60A5FA' };
  return { icon: 'thunderstorm', color: '#6366F1' };
};

const WeatherIcon = ({ code, size = 56 }) => {
  const meta = getMeta(code);
  return <Ionicons name={meta.icon} size={size} color={meta.color} />;
};

export default WeatherIcon;