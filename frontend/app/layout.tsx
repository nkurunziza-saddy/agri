import type { Metadata } from 'next';
import './globals.css';

export const metadata: Metadata = {
  title: 'AgaciroNet - Smart Cooperative Network',
  description: 'Digital platform connecting farmers, cooperatives, and buyers with AI-driven insights',
  manifest: '/manifest.json',
  themeColor: '#22c55e',
  viewport: 'width=device-width, initial-scale=1, maximum-scale=1, user-scalable=no',
};

export default function RootLayout({
  children,
}: {
  children: React.ReactNode;
}) {
  return (
    <html lang="en">
      <body>{children}</body>
    </html>
  );
}

