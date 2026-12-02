import { confirmed, provisional, tbc, type WeddingContent } from './types.ts';

/**
 * Wedding content. Placeholders are marked `provisional` or `tbc` and shown
 * as "to be confirmed" until replaced with real details.
 */
export const wedding: WeddingContent = {
	couple: provisional('Name & Name'),
	letter: provisional({
		en: 'We would love for you to join us for a weekend in Poland: a celebration in Kraków, and a relaxed day together in the mountains. Our personal letter will follow here.',
		nb: 'Vi vil så gjerne at du blir med oss på en helg i Polen: en feiring i Kraków og en rolig dag sammen i fjellene. Vårt personlige brev kommer her.',
		ru: 'Мы будем очень рады, если вы проведёте с нами выходные в Польше: праздник в Кракове и спокойный день вместе в горах. Здесь появится наше личное письмо.'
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
		{ title: { en: 'Dress code', nb: 'Antrekk', ru: 'Дресс-код' }, body: tbc },
		{ title: { en: 'Accommodation', nb: 'Overnatting', ru: 'Проживание' }, body: tbc },
		{ title: { en: 'Getting there', nb: 'Reise', ru: 'Как добраться' }, body: tbc },
		{ title: { en: 'Gifts', nb: 'Gaver', ru: 'Подарки' }, body: tbc },
		{ title: { en: 'Contact', nb: 'Kontakt', ru: 'Контакты' }, body: tbc }
	],
	closing: provisional('Name & Name')
};
