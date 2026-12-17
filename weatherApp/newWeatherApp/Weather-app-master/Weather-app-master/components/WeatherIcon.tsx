import { Ionicons } from '@expo/vector-icons';
import { weatherMeta } from '../lib/weather';

type Props = {
  code: number;
  size?: number;
  color?: string;
};

export default function WeatherIcon({ code, size = 56, color }: Props) {
  const meta = weatherMeta(code);
  return <Ionicons name={meta.icon} size={size} color={color ?? meta.accent} />;
}
