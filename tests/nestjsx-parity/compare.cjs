const assert = require('node:assert/strict');
const {execFileSync} = require('node:child_process');
const {RequestQueryParser, RequestQueryBuilder} = require('@nestjsx/crud-request');

const cases = [
  ['builder_encoding', {operation:'build'}],
  ['selection_pagination_aliases', {query:{select:'id,label', per_page:'10', page:'2', offset:'3'}}],
  ['filters_or_join_sort', {query:{filter:['age||$gte||21','enabled||$eq||true'], or:'role||$eq||staff', join:'team||title', sort:'label,ASC'}}],
  ['search_precedes_filters', {query:{s:JSON.stringify({label:{$eq:'Ada'}}), filter:'quantity||$gte||1'}}],
  ['single_item_in_list', {query:{filter:'id||$in||7'}}],
  ['between_range', {query:{filter:'age||$between||21,65'}}],
  ['numeric_route_param', {operation:'params', query:{id:'42'}}],
  ['cache_soft_delete_flags', {query:{cache:'0', include_deleted:'1'}}],
  ['invalid_number', {query:{page:'two'}}],
  ['invalid_sort', {query:{sort:'title,SIDEWAYS'}}],
  ['iso_date_value', {query:{filter:'createdAt||$gte||2026-01-02T01:00:00+01:00'}}],
  ['large_identifier', {query:{filter:'id||$eq||9007199254740993'}}],
  ['fractional_pagination', {query:{limit:'1.5'}}],
  ['array_search_is_not_an_object', {query:{s:'[1,2]'}}],
  ['reuse_does_not_keep_stale_query', {operation:'reuse', initial:{filter:'age||$gte||21', page:'3'}, query:{}}],
];
const keys = ['fields','paramsFilter','search','filter','or','join','sort','limit','offset','page','cache','includeDeleted'];

function nodeProbe(input) {
  try {
    if (input.operation === 'build') {
      const b = RequestQueryBuilder.create().select(['id','label'])
        .setFilter(['label','$eq','Café & tea']).setJoin(['team',['title']])
        .sortBy(['label','ASC']).setLimit(10);
      return {value:[b.query(false), b.query(true)]};
    }
    const p = RequestQueryParser.create();
    if (input.operation === 'reuse') p.parseQuery(input.initial);
    if (input.operation === 'params') {
      p.parseParams(input.query, {id:{field:'entityId',type:'number',primary:true}});
    } else p.parseQuery(input.query);
    const value = p.getParsed();
    return {value:Object.fromEntries(keys.map(key => [key,value[key] ?? null]))};
  } catch (error) {
    return {error:error.message};
  }
}

let equivalent = 0;
for (const [name,input] of cases) {
  const upstream = JSON.parse(JSON.stringify(nodeProbe(input)));
  const rust = JSON.parse(execFileSync(process.argv[2], [JSON.stringify(input)], {
    encoding:'utf8', timeout:10000
  }));
  if (name === 'array_search_is_not_an_object') {
    assert.deepEqual(rust, {error:'Invalid search param. JSON expected'});
  } else if (name === 'reuse_does_not_keep_stale_query') {
    assert.deepEqual(rust.value.filter, []);
    assert.equal(rust.value.page, null);
  } else {
    assert.deepEqual(rust, upstream, name);
    equivalent++;
  }
  console.log(name + ': PASS');
}
console.log(equivalent + '/15 equivalent; two deliberate Rust behaviors asserted');
