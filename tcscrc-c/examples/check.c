/*
 * What tcscrc-c gives, as C uses it: an algorithm found by an alias, its
 * check value computed whole and in pieces, a CRC of one's own, a refused
 * one, a value written in both orders, and the simple checksums.
 * examples/check.cpp prints the
 * same lines through the C++ class; tests/c_and_cpp.rs runs both and
 * compares them with what it expects.
 */

#include <inttypes.h>
#include <stdio.h>
#include <string.h>

#include "tcscrc-c.h"

/**
 * Prints a value as hexadecimal.
 *
 * @param what  What it is.
 * @param value The value.
 */
static void show(const char *what, tcscrc_u128 value)
{
	printf("%s 0x%016" PRIx64 "%016" PRIx64 "\n", what, value.hi,
	       value.lo);
}

/**
 * Runs the checks.
 *
 * @return 0, or 1 where a call failed.
 */
int main(void)
{
	const uint8_t *nine = (const uint8_t *)"123456789";
	const tcscrc_algorithm *found = tcscrc_find("crc-16/ccitt");
	tcscrc_params params;
	tcscrc_u128 check, got;
	tcscrc_crc *crc = NULL;
	tcscrc_digest digest;
	uint8_t bytes[3];

	printf("catalogue %zu\n", tcscrc_catalogue_len());
	if (!found)
		return 1;
	printf("found %s, alias 0 %s, of %zu\n", tcscrc_algorithm_name(found),
	       tcscrc_algorithm_alias(found, 0),
	       tcscrc_algorithm_alias_count(found));
	if (tcscrc_algorithm_params(found, &params, &check, NULL) ||
	    tcscrc_crc_new(&params, &crc))
		return 1;
	show("check", check);
	if (tcscrc_checksum(crc, nine, 9, &got))
		return 1;
	show("whole", got);
	if (tcscrc_digest_begin(crc, &digest) ||
	    tcscrc_digest_update(&digest, nine, 4) ||
	    tcscrc_digest_update(&digest, nine + 4, 5) ||
	    tcscrc_digest_finish(&digest, &got))
		return 1;
	show("pieces", got);
	printf("bytes %zu\n", tcscrc_crc_bytes(crc));
	tcscrc_crc_free(crc);

	/* CRC-82/DARC, the widest, stated by hand rather than found. */
	memset(&params, 0, sizeof params);
	params.width = 82;
	params.refin = params.refout = true;
	params.poly.hi = 0x308c;
	params.poly.lo = 0x111011401440411ULL;
	if (tcscrc_crc_new(&params, &crc))
		return 1;
	if (tcscrc_checksum(crc, nine, 9, &got))
		return 1;
	show("darc", got);
	tcscrc_crc_free(crc);

	params.poly.lo &= ~(uint64_t)1;
	printf("even %s\n",
	       tcscrc_status_message(tcscrc_crc_new(&params, &crc)));

	got.hi = 0;
	got.lo = 0x123456;
	if (tcscrc_put(got, TCSCRC_BIG, bytes, 3))
		return 1;
	printf("big %02x %02x %02x\n", bytes[0], bytes[1], bytes[2]);
	if (tcscrc_put(got, TCSCRC_LITTLE, bytes, 3))
		return 1;
	printf("little %02x %02x %02x\n", bytes[0], bytes[1], bytes[2]);
	printf("unknown %s\n",
	       tcscrc_find("CRC-99/NOTHING") ? "found" : "none");

	/* The simple checksums: one found by name, its check in two pieces. */
	{
		const tcscrc_simple *sum = tcscrc_find_simple("sum16");
		tcscrc_u128 zero = {0, 0};

		int xor = tcscrc_simple_combine(sum) == TCSCRC_XOR;

		printf("simple %zu, %s, %u bits, %s\n", tcscrc_simple_len(),
		       tcscrc_simple_name(sum), tcscrc_simple_width(sum),
		       xor ? "xor" : "sum");
		if (tcscrc_simple_update(sum, zero, nine, 4, &got) ||
		    tcscrc_simple_update(sum, got, nine + 4, 5, &got))
			return 1;
		show("sum", got);
		sum = tcscrc_find_simple("XOR-8");
		if (tcscrc_simple_update(sum, zero, nine, 9, &got))
			return 1;
		show("xor", got);
	}
	return 0;
}
