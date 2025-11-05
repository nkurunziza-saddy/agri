import { openai } from '@ai-sdk/openai';
import { streamText, convertToModelMessages, type UIMessage } from 'ai';
import { NextRequest } from 'next/server';

export const maxDuration = 30;

export async function POST(req: NextRequest) {
  try {
    const { messages } = await req.json();
    
    if (!messages || !Array.isArray(messages)) {
      return new Response(
        JSON.stringify({ error: 'Invalid request: messages array required' }),
        { status: 400, headers: { 'Content-Type': 'application/json' } }
      );
    }
    
    // Fetch historical sales data from backend
    const backendUrl = process.env.NEXT_PUBLIC_API_URL || 'http://localhost:3001';
    const authHeader = req.headers.get('Authorization') || '';
    
    const salesResponse = await fetch(`${backendUrl}/api/sales/stats`, {
      headers: {
        'Authorization': authHeader,
        'Content-Type': 'application/json',
      },
    });
    
    const salesStats = salesResponse.ok ? await salesResponse.json() : null;
    
    // Build context for the AI
    const salesContext = salesStats
      ? `Historical sales data:\nAverage price per unit: ${salesStats.avg_price_per_unit}\nTotal sales: ${salesStats.total_sales}\nTotal quantity: ${salesStats.total_quantity}\n\n`
      : 'No historical sales data available.\n\n';
    
    const systemPrompt = `You are an agricultural AI assistant helping predict crop prices for Rwandan smallholder farmers.
${salesContext}
Analyze the market trends and provide price forecasts based on:
- Historical price data
- Market demand patterns
- Seasonal price variations
- Economic factors affecting agriculture in Rwanda

Provide specific price predictions with reasoning and market insights.`;

    const result = streamText({
      model: openai('gpt-4o'),
      system: systemPrompt,
      messages: convertToModelMessages(messages as UIMessage[]),
      maxTokens: 1000,
    });

    return result.toUIMessageStreamResponse();
  } catch (error: any) {
    console.error('AI price forecast error:', error);
    return new Response(
      JSON.stringify({ error: 'Failed to generate price forecast' }),
      { status: 500, headers: { 'Content-Type': 'application/json' } }
    );
  }
}

