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
    
    // Fetch historical harvest data from backend
    const backendUrl = process.env.NEXT_PUBLIC_API_URL || 'http://localhost:3001';
    const authHeader = req.headers.get('Authorization') || '';
    
    const harvestsResponse = await fetch(`${backendUrl}/api/harvests/stats`, {
      headers: {
        'Authorization': authHeader,
        'Content-Type': 'application/json',
      },
    });
    
    const harvestStats = harvestsResponse.ok ? await harvestsResponse.json() : [];
    
    // Build context for the AI
    const harvestContext = harvestStats.length > 0 
      ? `Historical harvest data:\n${JSON.stringify(harvestStats, null, 2)}\n\n`
      : 'No historical harvest data available.\n\n';
    
    const systemPrompt = `You are an agricultural AI assistant helping smallholder farmers in Rwanda predict crop yields.
${harvestContext}
Analyze the historical data and provide yield predictions based on:
- Historical yield patterns
- Seasonal trends
- Crop types and their typical yields
- Any patterns you observe in the data

Provide specific, actionable predictions with reasoning.`;

    const result = streamText({
      model: openai('gpt-4o'),
      system: systemPrompt,
      messages: convertToModelMessages(messages as UIMessage[]),
      maxTokens: 1000,
    });

    return result.toUIMessageStreamResponse();
  } catch (error: any) {
    console.error('AI yield prediction error:', error);
    return new Response(
      JSON.stringify({ error: 'Failed to generate yield prediction' }),
      { status: 500, headers: { 'Content-Type': 'application/json' } }
    );
  }
}

