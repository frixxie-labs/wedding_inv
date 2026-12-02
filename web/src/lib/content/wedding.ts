import { confirmed, provisional, tbc, type WeddingContent } from './types.ts';

/**
 * Wedding content. Placeholders are marked `provisional` or `tbc` and shown
 * as "to be confirmed" until replaced with real details.
 */
export const wedding: WeddingContent = {
	couple: confirmed('Viktoria & Fredrik'),
	letter: provisional({
		en: 'Dear friends and family, we are getting married! We would love for you to join us for a weekend in Poland: a celebration on a rooftop in Kraków, followed by a relaxed day together in the Tatra mountains. Having you there would mean the world to us.',
		nb: 'Kjære venner og familie, vi skal gifte oss! Vi vil så gjerne at dere blir med oss på en helg i Polen: en feiring på en takterrasse i Kraków, etterfulgt av en rolig dag sammen i Tatrafjellene. Det ville bety alt for oss å ha dere der.',
		ru: 'Дорогие друзья и родные, мы женимся! Мы будем очень рады, если вы проведёте с нами выходные в Польше: праздник на крыше в Кракове, а затем спокойный день вместе в Татрах. Ваше присутствие очень много для нас значит.'
	}),
	day1: {
		id: 'day1',
		date: provisional('2027-06-11'),
		title: { en: 'The wedding day', nb: 'Bryllupsdagen', ru: 'День свадьбы' },
		description: {
			en: 'Reception and party on the rooftop of Hotel Kossak in Kraków.',
			nb: 'Mottakelse og fest på takterrassen på Hotel Kossak i Kraków.',
			ru: 'Приём и праздник на крыше отеля Kossak в Кракове.'
		},
		venue: confirmed({
			name: {
				en: 'Hotel Kossak, rooftop restaurant',
				nb: 'Hotel Kossak, takrestauranten',
				ru: 'Отель Kossak, ресторан на крыше'
			},
			address: provisional('plac Kossaka 1, 31-106 Kraków, Poland'),
			mapUrl: provisional(
				'https://www.google.com/maps/search/?api=1&query=Hotel+Kossak+Krak%C3%B3w'
			)
		}),
		timeline: [
			{
				time: tbc,
				title: { en: 'Welcome reception', nb: 'Velkomstmottakelse', ru: 'Приветственный приём' }
			},
			{ time: tbc, title: { en: 'Dinner', nb: 'Middag', ru: 'Ужин' } },
			{ time: tbc, title: { en: 'Party', nb: 'Fest', ru: 'Вечеринка' } }
		]
	},
	day2: {
		id: 'day2',
		date: provisional('2027-06-12'),
		title: { en: 'A day in Zakopane', nb: 'En dag i Zakopane', ru: 'День в Закопане' },
		description: {
			en: 'A relaxed day trip to the Tatra mountains, centred on the thermal baths.',
			nb: 'En rolig dagstur til Tatrafjellene, med termalbadene som høydepunkt.',
			ru: 'Спокойная поездка в Татры, главное событие дня — термальные бассейны.'
		},
		venue: tbc,
		timeline: [
			{
				time: tbc,
				title: {
					en: 'Departure from Kraków',
					nb: 'Avreise fra Kraków',
					ru: 'Отправление из Кракова'
				}
			},
			{ time: tbc, title: { en: 'Thermal baths', nb: 'Termalbad', ru: 'Термальные бассейны' } },
			{
				time: tbc,
				title: { en: 'Return to Kraków', nb: 'Retur til Kraków', ru: 'Возвращение в Краков' }
			}
		],
		meetingPoint: tbc,
		transport: tbc,
		bring: provisional({
			en: 'Swimwear, a towel and comfortable shoes.',
			nb: 'Badetøy, håndkle og gode sko.',
			ru: 'Купальник, полотенце и удобная обувь.'
		}),
		costs: tbc,
		return: tbc
	},
	details: [
		{
			title: { en: 'Dress code', nb: 'Antrekk', ru: 'Дресс-код' },
			body: provisional({
				en: 'Festive. Bring a warm layer for the rooftop in the evening.',
				nb: 'Festantrekk. Ta med et varmt plagg til takterrassen om kvelden.',
				ru: 'Праздничный. Возьмите что-нибудь тёплое на вечер на крыше.'
			})
		},
		{
			title: { en: 'Accommodation', nb: 'Overnatting', ru: 'Проживание' },
			body: provisional({
				en: 'We recommend staying in Kraków’s Old Town, within walking distance of Hotel Kossak.',
				nb: 'Vi anbefaler overnatting i gamlebyen i Kraków, i gangavstand fra Hotel Kossak.',
				ru: 'Рекомендуем остановиться в Старом городе Кракова, недалеко от отеля Kossak.'
			})
		},
		{
			title: { en: 'Getting there', nb: 'Reise', ru: 'Как добраться' },
			body: provisional({
				en: 'Fly to Kraków John Paul II Airport (KRK). The city centre is about 30 minutes away by train or taxi.',
				nb: 'Fly til Kraków lufthavn (KRK). Sentrum er omtrent 30 minutter unna med tog eller taxi.',
				ru: 'Прилетайте в аэропорт Кракова (KRK). До центра около 30 минут на поезде или такси.'
			})
		},
		{
			title: { en: 'Gifts', nb: 'Gaver', ru: 'Подарки' },
			body: provisional({
				en: 'Your presence is the greatest gift.',
				nb: 'At dere kommer er den største gaven.',
				ru: 'Ваше присутствие — лучший подарок.'
			})
		},
		{ title: { en: 'Contact', nb: 'Kontakt', ru: 'Контакты' }, body: tbc }
	],
	closing: confirmed('Viktoria & Fredrik')
};
