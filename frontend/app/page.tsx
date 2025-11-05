import Link from 'next/link';

export default function Home() {
  return (
    <main className="min-h-screen bg-gradient-to-br from-green-50 to-green-100">
      <div className="container mx-auto px-4 py-16">
        <div className="text-center mb-12">
          <h1 className="text-5xl font-bold text-gray-900 mb-4">
            AgaciroNet
          </h1>
          <p className="text-xl text-gray-700 mb-8">
            Smart Cooperative Network for Smallholder Farmers
          </p>
          <div className="flex flex-col sm:flex-row gap-4 justify-center">
            <Link
              href="/login"
              className="px-6 py-3 bg-primary-600 text-white rounded-lg hover:bg-primary-700 transition-colors"
            >
              Login
            </Link>
            <Link
              href="/marketplace"
              className="px-6 py-3 bg-white text-primary-600 border-2 border-primary-600 rounded-lg hover:bg-primary-50 transition-colors"
            >
              Browse Marketplace
            </Link>
          </div>
        </div>

        <div className="grid md:grid-cols-3 gap-8 mt-16">
          <div className="bg-white p-6 rounded-lg shadow-md">
            <h2 className="text-2xl font-semibold mb-3 text-primary-700">For Farmers</h2>
            <p className="text-gray-600">
              Log your harvests, track earnings, and get AI-powered insights on crop yields and recommendations.
            </p>
          </div>
          <div className="bg-white p-6 rounded-lg shadow-md">
            <h2 className="text-2xl font-semibold mb-3 text-primary-700">For Co-ops</h2>
            <p className="text-gray-600">
              Manage members, track production, negotiate deals, and access real-time analytics for your cooperative.
            </p>
          </div>
          <div className="bg-white p-6 rounded-lg shadow-md">
            <h2 className="text-2xl font-semibold mb-3 text-primary-700">For Buyers</h2>
            <p className="text-gray-600">
              Browse available crops from cooperatives, view quality metrics, and connect directly with producers.
            </p>
          </div>
        </div>
      </div>
    </main>
  );
}

